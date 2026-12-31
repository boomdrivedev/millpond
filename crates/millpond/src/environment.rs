//! What each adapter's run sees: folders of programs, a home folder and a
//! folder for passing files that millpond gives it, a few of the host's
//! variables, those that a trusted adapter's declaration names in `pass_env`,
//! and nothing else of the environment that millpond itself was started with.
//! The key and the few are timber's for its adapters, so a person learns them
//! once.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use nix::unistd::User;
use weir_capture::declaration::Declaration;

use crate::boom::runnable;

/// The key of a declaration that names further variables of the host's.
pub const PASS_ENV: &str = "pass_env";

/// The key of a declaration that names the programs its adapter runs.
pub const PROGRAMS: &str = "programs";

/// The variables of the host's that each adapter's run sees where they are
/// set; one that ends `*` is each variable that it begins. The page on how
/// millpond works says for each why it is here.
const SEEN: [&str; 20] = [
    // The locale: how text is read, sorted and shown.
    "LANG",
    "LANGUAGE",
    "LC_*",
    "LOCALE_ARCHIVE",
    // The certificates that a program trusts a server by.
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "NIX_SSL_CERT_FILE",
    "NODE_EXTRA_CA_CERTS",
    "CURL_CA_BUNDLE",
    "REQUESTS_CA_BUNDLE",
    "GIT_SSL_CAINFO",
    "AWS_CA_BUNDLE",
    // The proxy that a network is reached through.
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "no_proxy",
];

/// The variables that millpond gives each adapter's run itself, which no
/// declaration names.
const GIVEN: [&str; 3] = ["PATH", "HOME", "TMPDIR"];

/// What the variables of the capture contract begin with.
const CAPTURE: &str = "CAPTURE_";

/// What a declaration says that its adapter needs of the host, beside its
/// secrets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Needs {
    /// Variables of the host's, each by its whole name.
    pub pass_env: Vec<String>,
    /// Programs, each by its name or by an absolute path.
    pub programs: Vec<String>,
}

impl Needs {
    /// What the table `[adapter.<name>]` of `text`, a declaration's file,
    /// names under [`PASS_ENV`] and [`PROGRAMS`], each empty where it is left
    /// out.
    pub fn read(text: &str, name: &str) -> Result<Needs, String> {
        let table: toml::Table = text
            .parse()
            .map_err(|error: toml::de::Error| error.to_string())?;
        let adapter = table.get("adapter").and_then(|all| all.get(name));
        let list = |key: &str, of: &str| -> Result<Vec<String>, String> {
            let Some(value) = adapter.and_then(|adapter| adapter.get(key)) else {
                return Ok(Vec::new());
            };
            let items = value.as_array().and_then(|items| {
                let items = items.iter().map(|item| item.as_str().map(str::to_string));
                items.collect::<Option<Vec<String>>>()
            });
            items.ok_or_else(|| {
                format!("`adapter.{name}.{key}` is no list of strings: {key} names {of}")
            })
        };
        let pass_env = list(PASS_ENV, "variables of the host's, each by its whole name")?;
        for variable in &pass_env {
            let why = if variable.is_empty()
                || variable.contains(['=', '\0', '*'])
                || variable.contains(char::is_whitespace)
            {
                format!("{PASS_ENV} names variables, each by its whole name")
            } else if GIVEN.contains(&variable.as_str()) || variable.starts_with(CAPTURE) {
                format!("{variable} is millpond's to set")
            } else {
                continue;
            };
            return Err(format!(
                "`adapter.{name}.{PASS_ENV}` names {variable:?}, and {why}"
            ));
        }
        let programs = list(PROGRAMS, "programs, each by its name or an absolute path")?;
        let odd = programs.iter().find(|program| {
            program.is_empty() || (program.contains('/') && !Path::new(program).is_absolute())
        });
        if let Some(program) = odd {
            return Err(format!(
                "`adapter.{name}.{PROGRAMS}` names {program:?}, and {PROGRAMS} names programs, each by its name or an absolute path"
            ));
        }
        Ok(Needs { pass_env, programs })
    }
}

/// Where each adapter's run finds programs and its account's files.
/// It comes from the computer's list of users, so no variable moves it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ground {
    home: PathBuf,
    folders: Vec<PathBuf>,
}

impl Ground {
    /// The ground of the account that runs millpond.
    pub fn of_this_account() -> Result<Ground, String> {
        User::from_uid(nix::unistd::Uid::effective())
            .ok()
            .flatten()
            .map(|user| Ground::of(&user.name, &user.dir))
            .ok_or_else(|| {
                "this computer's list of users does not name the account that runs millpond, so its home folder is not known".into()
            })
    }

    /// The ground of the account `name` whose home folder is `home`: Nix's
    /// folders of programs, then Homebrew's, then the system's.
    fn of(name: &str, home: &Path) -> Ground {
        let folders = vec![
            home.join(".nix-profile/bin"),
            Path::new("/etc/profiles/per-user").join(name).join("bin"),
            "/run/current-system/sw/bin".into(),
            "/nix/var/nix/profiles/default/bin".into(),
            "/opt/homebrew/bin".into(),
            "/usr/local/bin".into(),
            "/usr/bin".into(),
            "/bin".into(),
            "/usr/sbin".into(),
            "/sbin".into(),
        ];
        Ground {
            home: home.to_path_buf(),
            folders,
        }
    }

    /// Why `declaration`'s adapter, which needs `needs`, cannot run here, with
    /// what to do; none where each of its programs is found, and none of its
    /// secrets has the name of a variable that millpond gives. `beside` is the
    /// folder that it runs in.
    pub fn lacks(&self, declaration: &Declaration, needs: &Needs, beside: &Path) -> Option<String> {
        let mut secrets = declaration.secrets.iter();
        if let Some(secret) = secrets.find(|secret| GIVEN.contains(&secret.as_str())) {
            return Some(format!(
                "its declaration names the secret `{secret}`, which millpond sets itself for each adapter: give the secret another name"
            ));
        }
        std::iter::once(&declaration.command[0])
            .chain(&needs.programs)
            .find_map(|program| self.misses(program, beside))
    }

    /// Why `program` is not found, with what to do; none where it is.
    fn misses(&self, program: &str, beside: &Path) -> Option<String> {
        if program.contains('/') {
            let found = runnable(&beside.join(program));
            return (!found).then(|| {
                format!("it needs the program `{program}`, and no program is there: install it there, or name its path in the declaration")
            });
        }
        if self.folders.iter().any(|dir| runnable(&dir.join(program))) {
            return None;
        }
        let folders: Vec<String> = self
            .folders
            .iter()
            .map(|dir| dir.display().to_string())
            .collect();
        Some(format!(
            "it needs the program `{program}`, which is in none of the folders that an adapter finds programs in: install it in one of them, or link it from one: {}",
            folders.join(", ")
        ))
    }

    /// The whole environment of an adapter's run, before what the capture
    /// contract and its secrets add: of `host`, millpond's own variables,
    /// those of [`SEEN`] and of `passed`, and then [`GIVEN`], with `passing`
    /// the folder for its passing files.
    pub fn variables(
        &self,
        host: impl IntoIterator<Item = (OsString, OsString)>,
        passed: &[String],
        passing: &Path,
    ) -> Result<Vec<(OsString, OsString)>, String> {
        let path = std::env::join_paths(&self.folders)
            .map_err(|error| format!("its PATH cannot be written: {error}"))?;
        let mut seen: Vec<(OsString, OsString)> = host
            .into_iter()
            .filter(|(name, _)| {
                name.to_str().is_some_and(|name| {
                    SEEN.iter().any(|one| names(one, name)) || passed.iter().any(|one| one == name)
                })
            })
            .collect();
        let given = [path, self.home.clone().into(), passing.into()];
        seen.extend(GIVEN.iter().map(OsString::from).zip(given));
        Ok(seen)
    }
}

/// Whether `pattern` names the variable `name`: by its whole name, or, where
/// it ends `*`, by what the name begins with.
fn names(pattern: &str, name: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => name.starts_with(prefix),
        None => name == pattern,
    }
}

/// The page's part on what a run sees.
const PAGE: &str = "https://millpond.boomdrive.dev/how-it-works/#what-an-adapters-run-sees";

impl Needs {
    /// The variables of the host's that a run passes on by the declaration's
    /// word: those of `pass_env` where the run is a trusted adapter's, and
    /// else none.
    pub fn passed(&self, trusted: bool) -> &[String] {
        match trusted {
            true => &self.pass_env,
            false => &[],
        }
    }

    /// The line that follows the words of an adapter whose run was not
    /// complete. It claims no cause, and names each variable of `pass_env`
    /// that a run without trust did not pass on, never its value.
    pub fn hint(&self, trusted: bool) -> String {
        let begins = "millpond: an adapter sees few of the host's variables, and finds programs in fixed folders alone: name each program that it runs in `programs` of its declaration";
        let variables = if trusted {
            "and any other variable that it needs in `pass_env`".to_string()
        } else {
            let held = match self.pass_env.as_slice() {
                [] => String::new(),
                names => format!(", so {} did not pass here", names.join(", ")),
            };
            format!("and `pass_env` passes a variable only in a trusted adapter's run{held}")
        };
        format!("{begins}, {variables} ({PAGE})")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boom::tests::script;

    fn declares(more: &str) -> Result<Needs, String> {
        Needs::read(&format!("[adapter.headwater]\n{more}\n"), "headwater")
    }

    /// `pass_env` and `programs` are lists of whole names, and each other
    /// value is refused naming it (adapter-runs, "A declaration names what its
    /// adapter needs").
    #[test]
    fn a_declaration_names_whole_variables_and_programs() {
        assert_eq!(declares(""), Ok(Needs::default()));
        assert_eq!(
            declares("pass_env = [\"GH_HOST\"]\nprograms = [\"git\", \"/opt/x/gh\"]"),
            Ok(Needs {
                pass_env: vec!["GH_HOST".into()],
                programs: vec!["git".into(), "/opt/x/gh".into()],
            })
        );
        for (more, words) in [
            ("pass_env = \"GH_HOST\"", "pass_env` is no list of strings"),
            ("pass_env = [1]", "pass_env` is no list of strings"),
            ("pass_env = [\"\"]", "by its whole name"),
            ("pass_env = [\"GH_*\"]", "\"GH_*\", and pass_env names"),
            ("pass_env = [\"GH_HOST=x\"]", "by its whole name"),
            ("pass_env = [\"GH HOST\"]", "by its whole name"),
            ("pass_env = [\"PATH\"]", "PATH is millpond's to set"),
            ("pass_env = [\"HOME\"]", "HOME is millpond's to set"),
            ("pass_env = [\"TMPDIR\"]", "TMPDIR is millpond's to set"),
            (
                "pass_env = [\"CAPTURE_TRIGGER\"]",
                "CAPTURE_TRIGGER is millpond's to set",
            ),
            ("programs = \"git\"", "programs` is no list of strings"),
            ("programs = [\"\"]", "by its name or an absolute path"),
            ("programs = [\"bin/git\"]", "\"bin/git\", and programs"),
        ] {
            let said = declares(more).unwrap_err();
            assert!(said.contains(words), "{more}: {said}");
            assert!(said.contains("adapter.headwater."), "{said}");
        }
    }

    /// Of the host's variables, a run sees the few and those that its
    /// declaration names, and its PATH, HOME and TMPDIR are millpond's own,
    /// whatever the host's are (adapter-runs, "An adapter's run sees only
    /// what it is given").
    #[test]
    fn a_run_sees_the_few_and_those_that_are_named() {
        let ground = Ground::of("ada", Path::new("/home/ada"));
        let host = [
            ("PATH", "/tmp/x"),
            ("HOME", "/tmp/x"),
            ("TMPDIR", "/tmp/x"),
            ("LC_ALL", "C"),
            ("https_proxy", "http://proxy.acme.example"),
            ("GH_HOST", "git.acme.example"),
            ("GH_TOKEN", "x"),
            ("CAPTURE_TRIGGER", "7"),
        ]
        .map(|(name, value)| (OsString::from(name), OsString::from(value)));
        let needs = declares("pass_env = [\"GH_HOST\", \"UNSET\"]").unwrap();
        let seen = ground
            .variables(host, &needs.pass_env, Path::new("/run/passing"))
            .unwrap();
        let seen: Vec<(&str, &str)> = seen
            .iter()
            .map(|(name, value)| (name.to_str().unwrap(), value.to_str().unwrap()))
            .collect();
        assert_eq!(
            seen,
            [
                ("LC_ALL", "C"),
                ("https_proxy", "http://proxy.acme.example"),
                ("GH_HOST", "git.acme.example"),
                (
                    "PATH",
                    "/home/ada/.nix-profile/bin:/etc/profiles/per-user/ada/bin:/run/current-system/sw/bin:/nix/var/nix/profiles/default/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
                ),
                ("HOME", "/home/ada"),
                ("TMPDIR", "/run/passing"),
            ]
        );
    }

    /// A program that is in none of the folders is named with what to do, the
    /// adapter's own and each that its declaration names (adapter-runs, "A
    /// program that is not there").
    #[test]
    fn a_program_that_is_not_there_is_named() {
        let dir = tempfile::tempdir().unwrap();
        script(dir.path(), "git", "exit 0");
        let ground = Ground {
            home: dir.path().to_path_buf(),
            folders: vec![dir.path().to_path_buf()],
        };
        let lacks = |command: &str, programs: &[&str], secrets: &[&str]| {
            let owned = |names: &[&str]| names.iter().map(|name| (*name).to_string()).collect();
            let declaration = Declaration {
                name: "headwater".into(),
                command: vec![command.into(), "capture".into()],
                config: "config.schema.json".into(),
                secrets: owned(secrets),
                trigger: None,
            };
            let needs = Needs {
                pass_env: Vec::new(),
                programs: owned(programs),
            };
            ground.lacks(&declaration, &needs, dir.path())
        };
        assert_eq!(lacks("git", &["git"], &["GH_TOKEN"]), None);
        assert_eq!(lacks("./git", &[], &[]), None);
        let said = lacks("git", &["git", "gh"], &[]).unwrap();
        assert!(said.contains("the program `gh`"), "{said}");
        assert!(said.contains("install it in one of them"), "{said}");
        assert!(said.contains(dir.path().to_str().unwrap()), "{said}");
        let said = lacks("/no/such/headwater", &[], &[]).unwrap();
        assert!(said.contains("`/no/such/headwater`"), "{said}");
        let said = lacks("git", &[], &["PATH"]).unwrap();
        assert!(said.contains("the secret `PATH`"), "{said}");
    }

    /// `pass_env` passes its variables in a trusted adapter's run alone, and
    /// the line of any other run names those that did not pass (adapter-runs,
    /// "A variable that an adapter without trust names").
    #[test]
    fn a_run_without_trust_passes_no_variable_that_is_named() {
        let needs = declares("pass_env = [\"GH_HOST\", \"ACME_REGION\"]").unwrap();
        assert_eq!(needs.passed(true), needs.pass_env);
        assert_eq!(needs.passed(false), [""; 0]);
        let said = needs.hint(false);
        assert!(
            said.contains("so GH_HOST, ACME_REGION did not pass here"),
            "{said}"
        );
        assert!(!needs.hint(true).contains("did not pass"));
        assert!(!Needs::default().hint(false).contains("did not pass"));
    }
}
