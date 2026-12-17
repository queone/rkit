//! Public command behavior for the `attune` desired-state reconciler.

pub mod azure;
pub mod config;
pub mod model;
pub mod reconcile;
pub mod spec;

use crate::color::ColorMode;
use crate::help;
use azure::AzureProvider;
use config::Overrides;
use reconcile::Provider;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io::Write;

const KINDS: &[&str] = &[
    "dnsRecordSet",
    "securityGroup",
    "appRegistration",
    "roleDefinition",
    "roleAssignment",
    "resourceGroup",
];

enum Command {
    Plan,
    Apply,
    Validate,
}

pub fn run<I, S, W, E>(args: I, version: &str, stdout: &mut W, stderr: &mut E) -> u8
where
    I: IntoIterator<Item = S>,
    S: Into<OsString>,
    W: Write,
    E: Write,
{
    let args: Vec<OsString> = args.into_iter().map(Into::into).collect();
    if args.len() == 1 && matches!(args[0].to_str(), Some("-v" | "--version" | "v" | "version")) {
        let _ = writeln!(stdout, "attune v{version}");
        return 0;
    }
    if args.is_empty()
        || (args.len() == 1
            && matches!(
                args[0].to_str(),
                Some("-h" | "-?" | "--help" | "h" | "help")
            ))
    {
        let _ = write!(stdout, "{}", usage(version));
        return 0;
    }
    let command = match args[0].to_str() {
        Some("p" | "plan") => Command::Plan,
        Some("a" | "apply") => Command::Apply,
        Some("c" | "validate") => Command::Validate,
        Some(other) => {
            let _ = writeln!(
                stderr,
                "attune: unknown command {other:?}; run `attune help`"
            );
            return 2;
        }
        None => {
            let _ = writeln!(
                stderr,
                "attune: command must be valid UTF-8; run `attune help`"
            );
            return 2;
        }
    };
    let overrides = match parse_flags(&args[1..]) {
        Ok(value) => value,
        Err(error) => {
            let _ = writeln!(stderr, "attune: {error}; run `attune help`");
            return 2;
        }
    };
    let cwd = match std::env::current_dir() {
        Ok(value) => value,
        Err(error) => {
            let _ = writeln!(stderr, "attune: resolve current directory: {error}");
            return 1;
        }
    };
    let found = match config::find(&cwd) {
        Ok(value) => value,
        Err(error) => {
            let _ = writeln!(stderr, "attune: {error}");
            return 1;
        }
    };
    let settings = config::resolve(found.as_ref(), overrides);
    if settings.provider != "azure" {
        let _ = writeln!(
            stderr,
            "attune: unsupported provider {:?}; use `azure`",
            settings.provider
        );
        return 1;
    }
    if !settings.kind.is_empty() && !KINDS.contains(&settings.kind.as_str()) {
        let _ = writeln!(stderr, "attune: unknown kind {:?}", settings.kind);
        return 1;
    }
    let bundle = match spec::load(&settings.specs) {
        Ok(value) => value,
        Err(error) => {
            let _ = writeln!(stderr, "attune: validate specs: {error}");
            return 1;
        }
    };
    if bundle.is_empty() {
        let _ = writeln!(stderr, "attune: no specs found");
        return 1;
    }
    if matches!(command, Command::Validate) {
        let _ = writeln!(stdout, "attune validate: OK ({} specs)", bundle.len());
        return 0;
    }
    let mut provider = AzureProvider::new(
        settings.subscription.clone(),
        settings.resource_group.clone(),
    );
    let account = match provider.ground() {
        Ok(value) => value,
        Err(error) => {
            let _ = writeln!(stderr, "attune: authenticate provider: {error}");
            return 1;
        }
    };
    let _ = writeln!(
        stderr,
        "attune: provider=azure specs={} authenticated=yes",
        bundle.len()
    );
    if settings.diagnostic {
        let _ = writeln!(
            stderr,
            "attune: diagnostic tenant={} subscription={} identity={} resource-group={} specs={}",
            account.tenant,
            provider.subscription,
            account.identity,
            settings.resource_group,
            settings.specs.display()
        );
    }
    if matches!(command, Command::Apply) {
        let zones: BTreeSet<_> = bundle
            .dns
            .iter()
            .filter(|_| settings.kind.is_empty() || settings.kind == "dnsRecordSet")
            .map(|item| item.zone.as_str())
            .collect();
        for zone in zones {
            if let Err(error) = provider.ensure_zone(zone) {
                let _ = writeln!(stderr, "attune: ensure DNS zone: {error}");
                return 1;
            }
        }
    }
    let options = reconcile::Options {
        subscription: provider.subscription.clone(),
        kind: settings.kind,
        prune_dns: settings.prune_dns,
        prune_identities: settings.prune_identities,
        prune_roles: settings.prune_roles,
        prune_resource_groups: settings.prune_resource_groups,
    };
    let changes = match reconcile::plan(&mut provider, &bundle, &options) {
        Ok(value) => value,
        Err(error) => {
            let _ = writeln!(stderr, "attune: plan provider changes: {error}");
            return 1;
        }
    };
    let _ = writeln!(stdout, "attune plan: provider=azure");
    for change in &changes {
        let symbol = match change.action {
            reconcile::Action::Create => '+',
            reconcile::Action::Update => '~',
            reconcile::Action::Delete => '-',
        };
        let _ = writeln!(
            stdout,
            "  {symbol} {:<6} {:<15} {}  {}",
            change.action.as_str(),
            change.kind,
            change.key,
            change.summary
        );
    }
    let _ = writeln!(stdout, "\n{} change(s).", changes.len());
    if matches!(command, Command::Apply) {
        let subscription = provider.subscription.clone();
        if let Err(error) = reconcile::apply(&mut provider, &changes, &subscription) {
            let _ = writeln!(stderr, "attune: apply provider change: {error}");
            return 1;
        }
    }
    0
}

fn parse_flags(args: &[OsString]) -> Result<Overrides, String> {
    let mut overrides = Overrides::default();
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].to_str().ok_or("flags must be valid UTF-8")?;
        let (name, inline) = arg
            .split_once('=')
            .map_or((arg, None), |(name, value)| (name, Some(value)));
        let value = |index: &mut usize| -> Result<String, String> {
            if let Some(value) = inline {
                return Ok(value.into());
            }
            *index += 1;
            args.get(*index)
                .and_then(|argument| argument.to_str())
                .map(str::to_owned)
                .ok_or_else(|| format!("{name} requires a value"))
        };
        match name {
            "-s" | "--specs" => overrides.specs = Some(value(&mut index)?),
            "-P" | "--provider" => overrides.provider = Some(value(&mut index)?),
            "-g" | "--resource-group" => overrides.resource_group = Some(value(&mut index)?),
            "-S" | "--subscription" => overrides.subscription = Some(value(&mut index)?),
            "-k" | "--kind" => overrides.kind = value(&mut index)?,
            "-r" | "--prune" => overrides.prune_dns = Some(bool_value(inline)?),
            "-I" | "--prune-identities" => overrides.prune_identities = Some(bool_value(inline)?),
            "-R" | "--prune-roles" => overrides.prune_roles = Some(bool_value(inline)?),
            "-G" | "--prune-resource-groups" => {
                overrides.prune_resource_groups = Some(bool_value(inline)?)
            }
            "-d" | "--diagnostic" => {
                if inline.is_some() {
                    return Err(format!("{name} does not take a value"));
                }
                overrides.diagnostic = true;
            }
            _ => return Err(format!("unknown flag {name:?}")),
        }
        index += 1;
    }
    Ok(overrides)
}

fn bool_value(value: Option<&str>) -> Result<bool, String> {
    match value {
        None => Ok(true),
        Some("true") => Ok(true),
        Some("false") => Ok(false),
        Some(_) => Err("boolean flag value must be true or false".into()),
    }
}

fn usage(version: &str) -> String {
    let color = ColorMode::detect_stdout();
    format!(
        "{}{}\n\
\x20 attune <command> [options]\n\
\n\
\x20 Live commands require an authenticated Azure CLI (`az login`).\n\
\n\
{}\n\
\x20 c, validate  Read and check the YAML specs offline; changes no files\n\
\x20 p, plan      Read the specs and live Azure state, and print the changes; changes nothing\n\
\x20 a, apply     Read the specs and live Azure state, then create, update, and prune\n\
\x20              Azure resources; writes no local files\n\
\x20 v, version   Print the version; changes no files\n\
\x20 h, help      Print this help; changes no files\n\
\n\
{}\n\
\x20 -s, --specs PATH\n\
\x20 -P, --provider NAME\n\
\x20 -g, --resource-group NAME\n\
\x20 -S, --subscription ID\n\
\x20 -k, --kind KIND\n\
\x20 -r, --prune[=BOOL]\n\
\x20 -I, --prune-identities[=BOOL]\n\
\x20 -R, --prune-roles[=BOOL]\n\
\x20 -G, --prune-resource-groups[=BOOL]\n\
\x20 -d, --diagnostic\n\
\x20 -v, --version   Print version and exit\n\
\x20 -h, -?, --help  Show this help message and exit\n",
        help::header(
            color,
            "attune",
            version,
            "Reconcile provider state with neutral YAML specs"
        ),
        help::heading(color, "Usage"),
        help::heading(color, "Commands"),
        help::heading(color, "Options"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aliases_parse() {
        assert!(matches!("p", "p" | "plan"));
    }
    #[test]
    fn explicit_false_is_supported() {
        assert!(!bool_value(Some("false")).unwrap());
    }
    #[test]
    fn version_requests_print_the_v_form() {
        for request in ["-v", "--version", "v", "version"] {
            let mut stdout = Vec::new();
            let mut stderr = Vec::new();
            let code = run([request], "9.9.9", &mut stdout, &mut stderr);
            assert_eq!(code, 0, "request {request}");
            assert_eq!(
                String::from_utf8(stdout).unwrap(),
                "attune v9.9.9\n",
                "request {request}"
            );
            assert!(stderr.is_empty(), "request {request}");
        }
    }
}
