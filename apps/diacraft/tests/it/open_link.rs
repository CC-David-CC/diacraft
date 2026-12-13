//! The desktop's opening of an address: every address is read by `url::Url` first, since `webbrowser` takes text it cannot read for the path of a file and hands
//! that to the browser. **No test opens a browser**: the part that would is a function the test gives. The addresses are read the same way on every system.

use std::sync::{Arc, Mutex};

use diacraft_desktop::open_link::{Handover, address_to_hand_over, opener_with};
use diacraft_ui_egui::OpenError;

#[test]
fn an_address_of_the_list_is_handed_on_as_url_writes_it() {
    for (url, written) in [
        ("https://example.org/a%20b", "https://example.org/a%20b"),
        ("HtTpS://Example.org/M", "https://example.org/M"),
        ("http://example.org", "http://example.org/"),
        ("ftp://files.example.org/pub", "ftp://files.example.org/pub"),
        ("ftps://anonymous@files.example.org/pub", "ftps://anonymous@files.example.org/pub"),
        ("mailto:a@example.org?subject=hi%20there", "mailto:a@example.org?subject=hi%20there"),
        ("https://example.org/a/../b", "https://example.org/b"),
    ] {
        assert_eq!(address_to_hand_over(url).as_deref(), Ok(written), "{url}");
        // What is handed on reads again as itself.
        assert_eq!(address_to_hand_over(written).as_deref(), Ok(written), "{written}");
    }
}

/// What `url::Url` refuses, `webbrowser` would take for the path of a file, with `..` going up from the folder DiaCraft was started in.
#[test]
fn an_address_that_url_does_not_read_is_refused_in_words() {
    for url in [
        "https://[bad/../../../../../etc/hosts",
        "ftp://[::1/x",
        "https://a<b/",
        "https://a%3Cb/",
        "https://exa%20mple.org/",
        "https://exa%7Cmple/..%2f..%2fetc",
        "https://example.org:999999/../../../../etc/hosts",
        "https://example.org:port/",
        "https://999.999.999.999/",
        "https://foo.09/",
        "https://xn--a/",
        "https://",
        "https:",
        "",
    ] {
        let words = address_to_hand_over(url).expect_err(url);
        assert!(!words.is_empty(), "{url}: a refusal in words");
    }
}

#[test]
fn a_file_a_path_a_backslash_a_control_character_and_another_scheme_are_refused_on_every_system() {
    for url in [
        "file:///etc/hosts",
        "FILE:///etc/hosts",
        "FiLe:/etc/hosts",
        "file:etc/hosts",
        "file://server/share/x",
        "file:\\\\server\\share\\x",
        "file:c:/windows/x",
        "file:///C:/Windows/System32/calc.exe",
        " file:///etc/hosts",
        "file%3a///etc/hosts",
        "/etc/hosts",
        "etc/hosts",
        "../../etc/hosts",
        "\\\\server\\share\\x",
        "//server/share/x",
        "C:\\Windows\\x.exe",
        "https:\\\\host\\share",
        "https://host\\..\\x",
        "https://example.org/a\nb",
        "https://example.org/a\rb",
        "https://example.org/a\tb",
        "ht\ttps://example.org/",
        "https://example.org/a\u{0}b",
        "https://example.org/a\u{7f}b",
        "https://example.org/a\u{2028}b",
        "https://example.org/a b",
        "-https://example.org/",
        "--help",
        "javascript:alert(1)",
        "data:text/html,x",
        "vbscript:msgbox(1)",
        "ms-msdt:/id",
        "smb://server/share",
    ] {
        address_to_hand_over(url).expect_err(url);
    }
}

/// The longest address handed on is 8192 bytes, as it is given and as `url` writes it.
#[test]
fn a_very_long_address_is_refused_in_words() {
    let at_the_limit = format!("https://example.org/{}", "a".repeat(8192 - "https://example.org/".len()));
    assert_eq!(address_to_hand_over(&at_the_limit).as_deref(), Ok(at_the_limit.as_str()));
    let past = format!("{at_the_limit}a");
    assert!(address_to_hand_over(&past).unwrap_err().contains("8192"));
    // Short as given, long as written: each é is six bytes once written.
    let grows = format!("https://example.org/{}", "é".repeat(2000));
    assert!(address_to_hand_over(&grows).unwrap_err().contains("8192"));
    assert!(address_to_hand_over(&format!("https://example.org/{}", "a".repeat(2_000_000))).unwrap_err().contains("8192"));
}

#[test]
fn the_opener_hands_on_only_what_it_checked_and_says_which_way_it_failed() {
    let log: Arc<Mutex<Vec<String>>> = Arc::default();
    let seen = Arc::clone(&log);
    let open = opener_with(move |handover| {
        seen.lock().unwrap().push(handover.written.to_owned());
        Ok(())
    });
    open("HTTPS://Example.org/x", None).unwrap();
    assert!(matches!(open("file:///etc/hosts", None), Err(OpenError::Refused(_))));
    assert!(matches!(open("https://[bad/../../x", Some("token")), Err(OpenError::Refused(_))));
    assert_eq!(*log.lock().unwrap(), ["https://example.org/x"], "nothing else reached the part that starts the browser");
    let failing = opener_with(|_| Err("no browser".to_owned()));
    match failing("https://example.org/", None) {
        Err(OpenError::NotStarted(why)) => assert_eq!(why, "no browser"),
        other => panic!("expected NotStarted, got {other:?}"),
    }
}

/// What each hand-over held: the address as given, as `url` wrote it, and the token.
type Handovers = Arc<Mutex<Vec<(String, String, Option<String>)>>>;

#[test]
fn the_opener_hands_on_the_address_as_given_as_url_wrote_it_and_the_token() {
    let log: Handovers = Arc::default();
    let seen = Arc::clone(&log);
    let open = opener_with(move |h: Handover<'_>| {
        seen.lock().unwrap().push((h.address.to_owned(), h.written.to_owned(), h.token.map(str::to_owned)));
        Ok(())
    });
    open("HTTPS://Example.org/x", Some("a-token")).unwrap();
    open("https://example.org/y", None).unwrap();
    let log = log.lock().unwrap();
    assert_eq!(log[0], ("HTTPS://Example.org/x".to_owned(), "https://example.org/x".to_owned(), Some("a-token".to_owned())));
    assert_eq!(log[1], ("https://example.org/y".to_owned(), "https://example.org/y".to_owned(), None));
}

/// On Linux the token reaches the browser through a helper, DiaCraft started again with the two variables in its own environment and in no other. **No test opens a
/// browser**: the launcher is the test's, and where the program itself runs, the "browser" is a script and the only programs it can find are none.
#[cfg(target_os = "linux")]
mod helper {
    use std::cell::RefCell;
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};
    use std::process::Command;
    use std::time::{Duration, Instant};

    use diacraft_desktop::open_link::{HELPER_ARGUMENT, HELPER_NOT_STARTED, HELPER_REFUSED, Handover, helper_command, run_helper, start_with_token};

    fn handover<'a>(token: Option<&'a str>) -> Handover<'a> {
        Handover { address: "HTTPS://Example.org/x", written: "https://example.org/x", token }
    }

    /// The environment changes a command makes, sorted.
    fn environment(command: &Command) -> Vec<(String, Option<String>)> {
        let mut changes: Vec<(String, Option<String>)> =
            command.get_envs().map(|(k, v)| (k.to_string_lossy().into_owned(), v.map(|v| v.to_string_lossy().into_owned()))).collect();
        changes.sort();
        changes
    }

    fn arguments(command: &Command) -> Vec<String> {
        command.get_args().map(|a| a.to_string_lossy().into_owned()).collect()
    }

    fn token_set(token: &str) -> Vec<(String, Option<String>)> {
        vec![("DESKTOP_STARTUP_ID".to_owned(), Some(token.to_owned())), ("XDG_ACTIVATION_TOKEN".to_owned(), Some(token.to_owned()))]
    }

    #[test]
    fn the_helper_command_holds_the_token_for_the_child_only_and_the_address_as_given() {
        let command = helper_command(Path::new("/opt/diacraft/diacraft"), "HTTPS://Example.org/x", "tok");
        assert_eq!(command.get_program(), "/opt/diacraft/diacraft");
        assert_eq!(arguments(&command), [HELPER_ARGUMENT, "HTTPS://Example.org/x"]);
        assert_eq!(environment(&command), token_set("tok"), "the two variables and no other change");
    }

    #[test]
    fn with_a_token_the_helper_is_started_and_this_process_opens_nothing() {
        let seen = RefCell::new(Vec::new());
        let answer = start_with_token(
            handover(Some("tok-9")),
            Ok(PathBuf::from("/opt/diacraft/diacraft")),
            |command: &mut Command| {
                seen.borrow_mut().push((arguments(command), environment(command)));
                Ok(Some(0))
            },
            |_| panic!("this process opens nothing when the helper did"),
        );
        assert_eq!(answer, Ok(()));
        let seen = seen.borrow();
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].0, [HELPER_ARGUMENT, "HTTPS://Example.org/x"]);
        assert_eq!(seen[0].1, token_set("tok-9"));
    }

    #[test]
    fn a_helper_that_started_no_browser_is_told_as_no_browser_and_tried_once() {
        let answer = start_with_token(
            handover(Some("tok")),
            Ok(PathBuf::from("/opt/diacraft/diacraft")),
            |_| Ok(Some(i32::from(HELPER_NOT_STARTED))),
            |_| panic!("the same browser is not tried twice"),
        );
        assert!(answer.is_err(), "{answer:?}");
    }

    /// With no token, and with a helper that cannot be started or ends in a way it should not, the address is opened in this process, as before.
    #[test]
    fn with_no_token_or_no_helper_the_address_is_opened_in_this_process_as_before() {
        #[derive(Clone, Copy)]
        enum Helper {
            Ends(Option<i32>),
            CannotStart,
            NoProgram,
        }
        for (token, helper, helper_runs) in [
            (None, Helper::Ends(Some(0)), 0),
            (Some(""), Helper::Ends(Some(0)), 0),
            (Some("tok"), Helper::NoProgram, 0),
            (Some("tok"), Helper::CannotStart, 1),
            (Some("tok"), Helper::Ends(Some(i32::from(HELPER_REFUSED))), 1),
            (Some("tok"), Helper::Ends(Some(1)), 1),
            (Some("tok"), Helper::Ends(None), 1),
        ] {
            let runs = RefCell::new(0);
            let here = RefCell::new(Vec::new());
            let program = match helper {
                Helper::NoProgram => Err(std::io::Error::other("the program is not known")),
                _ => Ok(PathBuf::from("/opt/diacraft/diacraft")),
            };
            let answer = start_with_token(
                handover(token),
                program,
                |_| {
                    *runs.borrow_mut() += 1;
                    match helper {
                        Helper::CannotStart => Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
                        Helper::Ends(code) => Ok(code),
                        Helper::NoProgram => Err(std::io::Error::other("started with no program")),
                    }
                },
                |url| {
                    here.borrow_mut().push(url.to_owned());
                    Err("here".to_owned())
                },
            );
            assert_eq!(*runs.borrow(), helper_runs, "{token:?}");
            assert_eq!(*here.borrow(), ["https://example.org/x"], "{token:?}: what url wrote, once");
            assert_eq!(answer, Err("here".to_owned()), "{token:?}: this process's own answer");
        }
    }

    /// → (exit status, what the opener was handed, what it said on standard error).
    fn run(args: &[&str], open: Result<(), String>) -> (Option<u8>, Vec<String>, String) {
        let handed = RefCell::new(Vec::new());
        let mut err = Vec::new();
        let status = run_helper(
            args.iter().map(|a| OsString::from(*a)),
            |url| {
                handed.borrow_mut().push(url.to_owned());
                open
            },
            &mut err,
        );
        (status, handed.into_inner(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn the_helper_hands_the_address_url_wrote_to_the_system() {
        let (status, handed, err) = run(&[HELPER_ARGUMENT, "HTTPS://Example.org/x"], Ok(()));
        assert_eq!(status, Some(0), "{err}");
        assert_eq!(handed, ["https://example.org/x"]);
    }

    /// Starting the program with the argument opens nothing the window would refuse: the same checks, the same words.
    #[test]
    fn the_helper_refuses_what_the_window_refuses_and_opens_nothing() {
        for address in [
            "file:///etc/hosts",
            "FiLe:///etc/hosts",
            "/etc/hosts",
            "C:\\Windows\\x.exe",
            "\\\\server\\share\\x",
            "javascript:alert(1)",
            "smb://server/share",
            "https://[bad/../../../../etc/hosts",
            "https://user@evil.example/",
            "https://@example.org/",
            "https://example.org/a b",
            "https://example.org/a\nb",
            "-https://example.org/",
            "",
        ] {
            let (status, handed, err) = run(&[HELPER_ARGUMENT, address], Ok(()));
            assert_eq!(status, Some(HELPER_REFUSED), "{address:?}");
            assert!(handed.is_empty(), "{address:?}: {handed:?}");
            assert!(err.contains("The address was not opened: "), "{address:?}: {err}");
        }
        for args in [&[HELPER_ARGUMENT][..], &[HELPER_ARGUMENT, "https://example.org/", "https://example.org/b"]] {
            let (status, handed, err) = run(args, Ok(()));
            assert_eq!(status, Some(HELPER_REFUSED), "{args:?}: {err}");
            assert!(handed.is_empty(), "{args:?}");
        }
    }

    #[test]
    fn a_browser_the_helper_cannot_start_is_its_exit_status() {
        let (status, handed, err) = run(&[HELPER_ARGUMENT, "https://example.org/"], Err("none found".to_owned()));
        assert_eq!(status, Some(HELPER_NOT_STARTED));
        assert_eq!(handed, ["https://example.org/"]);
        assert!(err.contains("none found"), "{err}");
    }

    #[test]
    fn only_the_first_argument_makes_the_program_the_helper() {
        for args in [
            &[][..],
            &["drawing.vsdx"],
            &["--control", "7997"],
            &["--help"],
            &["drawing.vsdx", HELPER_ARGUMENT],
            &["--", HELPER_ARGUMENT, "https://example.org/"],
        ] {
            let (status, handed, _) = run(args, Ok(()));
            assert_eq!((status, handed.len()), (None, 0), "{args:?}");
        }
    }

    /// A folder of this test's own, removed when it is dropped.
    struct Folder(PathBuf);

    impl Folder {
        fn new() -> Folder {
            let dir = std::env::temp_dir().join(format!("diacraft-linkfocus-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Folder(dir)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn files_under(dir: &Path) -> Vec<PathBuf> {
        let mut found = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                found.extend(files_under(&path));
            }
            found.push(path);
        }
        found
    }

    /// The program, started as the helper with an environment that holds nothing of the machine's: no display, no bus, no `PATH` to find a browser on. The only browser there is
    /// to find is the script `BROWSER` names, which writes down what it was given.
    #[test]
    fn the_program_started_as_the_helper_gives_the_browser_the_token_and_touches_nothing_of_the_persons() {
        use std::os::unix::fs::PermissionsExt;

        let folder = Folder::new();
        let (home, no_programs) = (folder.0.join("home"), folder.0.join("no-programs"));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&no_programs).unwrap();
        let (browser, seen) = (folder.0.join("recorder-browser"), folder.0.join("seen"));
        std::fs::write(&browser, "#!/bin/sh\nprintf '%s|%s|%s|end' \"$1\" \"$XDG_ACTIVATION_TOKEN\" \"$DESKTOP_STARTUP_ID\" > \"$SEEN_PATH\"\n")
            .unwrap();
        std::fs::set_permissions(&browser, std::fs::Permissions::from_mode(0o755)).unwrap();
        let helper = |address: &str, browser: &Path| {
            let mut command = Command::new(env!("CARGO_BIN_EXE_diacraft"));
            command
                .env_clear()
                .env("HOME", &home)
                .env("PATH", &no_programs)
                .env("BROWSER", browser)
                .env("SEEN_PATH", &seen)
                .env("DIACRAFT_NO_ERROR_BOX", "1")
                .env("XDG_ACTIVATION_TOKEN", "e2e-token")
                .env("DESKTOP_STARTUP_ID", "e2e-token")
                .arg(HELPER_ARGUMENT)
                .arg(address);
            command.output().unwrap()
        };

        let out = helper("HTTPS://Example.org/x", &browser);
        assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
        let start = Instant::now();
        let given = loop {
            let text = std::fs::read_to_string(&seen).unwrap_or_default();
            if text.ends_with("|end") {
                break text;
            }
            assert!(start.elapsed() < Duration::from_secs(20), "the browser script wrote nothing");
            std::thread::sleep(Duration::from_millis(20));
        };
        assert_eq!(given, "https://example.org/x|e2e-token|e2e-token|end");
        assert_eq!(files_under(&home), Vec::<PathBuf>::new(), "no settings, no lists, no log, nothing of the person's");

        let refused = helper("file:///etc/hosts", &browser);
        assert_eq!(refused.status.code(), Some(i32::from(HELPER_REFUSED)), "{}", String::from_utf8_lossy(&refused.stderr));
        assert!(String::from_utf8_lossy(&refused.stderr).contains("The address was not opened: "));

        let none = helper("https://example.org/", &folder.0.join("no-such-browser"));
        assert_eq!(none.status.code(), Some(i32::from(HELPER_NOT_STARTED)), "{}", String::from_utf8_lossy(&none.stderr));
        assert_eq!(files_under(&home), Vec::<PathBuf>::new());
    }
}

/// The web page the window wrote is shown through a `file:` address `url` makes from its path, and nothing but a plain `.html` or `.htm` file at a full path is.
#[test]
fn a_web_page_the_window_wrote_has_a_file_address_and_nothing_else_does() {
    use diacraft_desktop::open_link::file_address;
    let dir = std::env::temp_dir().join(format!("diacraft-file-open-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let page = dir.join("my plan.html");
    std::fs::write(&page, b"<!DOCTYPE html>").unwrap();
    let address = file_address(&page).unwrap();
    assert!(address.starts_with("file:///") && address.ends_with("/my%20plan.html"), "{address}");
    let htm = dir.join("A.HTM");
    std::fs::write(&htm, b"x").unwrap();
    assert!(file_address(&htm).is_ok(), "any case of .htm");
    // Not a web page, not a full path, not there, not a plain file.
    let text = dir.join("a.txt");
    std::fs::write(&text, b"x").unwrap();
    assert_eq!(file_address(&text), Err("the file is not a web page".to_owned()));
    assert_eq!(file_address(std::path::Path::new("plan.html")), Err("the file's place is not a full path".to_owned()));
    assert_eq!(file_address(&dir.join("gone.html")), Err("the file is not there".to_owned()));
    std::fs::create_dir(dir.join("folder.html")).unwrap();
    assert_eq!(file_address(&dir.join("folder.html")), Err("the file is not a plain file".to_owned()));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&page, dir.join("link.html")).unwrap();
        assert_eq!(file_address(&dir.join("link.html")), Err("the file is not a plain file".to_owned()), "a link is not followed");
    }
    std::fs::remove_dir_all(&dir).ok();
}
