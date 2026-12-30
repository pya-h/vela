#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing, clippy::panic)]

use std::process::{Command, Output};

const VELA: &str = env!("CARGO_BIN_EXE_vela");

fn vela(args: &[&str]) -> Output {
    Command::new(VELA).args(args).output().unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn example(name: &str) -> String {
    fn find(dir: &std::path::Path, name: &str) -> Option<String> {
        let entries = std::fs::read_dir(dir).ok()?;
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|e| e.path());
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = find(&path, name) {
                    return Some(found);
                }
            } else if path.file_stem().and_then(|s| s.to_str()) == Some(name)
                && path.extension().and_then(|s| s.to_str()) == Some("vela")
            {
                return Some(path.to_str().unwrap().to_string());
            }
        }
        None
    }
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples");
    find(&root, name).unwrap_or_else(|| format!("{}/examples/{}.vela", env!("CARGO_MANIFEST_DIR"), name))
}

#[test]
fn no_arguments_prints_usage() {
    let out = vela(&[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("error: no input file"));
    assert!(stderr(&out).contains("usage: vela"));
}

#[test]
fn lsp_command_is_recognized() {
    let out = vela(&["lsp"]);
    let err = stderr(&out);
    assert!(out.status.success() || err.contains("vela-lsp"));

    let help = vela(&["lsp", "--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).starts_with("usage: vela"));

    let bad = vela(&["lsp", "--unknown"]);
    assert_eq!(bad.status.code(), Some(2));
    assert!(stderr(&bad).contains("unknown lsp option"));
}

#[test]
fn help_prints_usage_and_succeeds() {
    let out = vela(&["--help"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).contains("usage: vela"));
}

#[test]
fn version_prints_version_and_succeeds() {
    let out = vela(&["--version"]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.starts_with("vela "), "{}", stdout);
}

#[test]
fn check_only_type_checks_without_building() {
    let dir = temp_dir("check");
    let out = vela(&[&example("hello"), "--check"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.starts_with("checked:"), "{}", stdout);
    assert!(out.stderr.is_empty(), "{}", stderr(&out));

    let exe = dir.join("should_not_be_created");
    let out = vela(&[&example("hello"), "--check", "-o", exe.to_str().unwrap()]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(!exe.exists(), "--check should not create an output file");

    let out = vela(&["does/not/exist.vela", "--check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).starts_with("error: cannot read 'does/not/exist.vela'"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn unknown_option_is_rejected() {
    let out = vela(&[&example("hello"), "--bogus"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("unknown option '--bogus'"));
}

#[test]
fn output_flag_requires_a_value() {
    let out = vela(&[&example("hello"), "-o"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("-o requires an output path"));
}

#[test]
fn options_may_come_before_the_input() {
    let out = vela(&["--emit-c", &example("hello")]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(String::from_utf8_lossy(&out.stdout).contains("int main(void)"));
}

#[test]
fn unreadable_input_has_no_fake_location() {
    let out = vela(&["does/not/exist.vela"]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.starts_with("error: cannot read 'does/not/exist.vela'"), "{}", err);
}

#[test]
fn diagnostics_show_the_source_line_and_caret() {
    let dir = std::env::temp_dir().join(format!("vela-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let src = dir.join("bad.vela");
    std::fs::write(&src, "task main()\n\tshow(missing)\nfi\n").unwrap();
    let out = vela(&[src.to_str().unwrap()]);
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(out.status.code(), Some(1));
    let expected = format!(
        "{}:2:7: error: unknown variable 'missing'\n 2 | \tshow(missing)\n   | \t     ^\n",
        src.display()
    );
    assert_eq!(stderr(&out), expected);
}

fn temp_dir(test: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("vela-cli-{}-{}", std::process::id(), test));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn output_cannot_overwrite_the_input() {
    let dir = temp_dir("overwrite");
    let src = dir.join("prog.vela");
    let source = "task main()\n    show(1)\nfi\n";
    std::fs::write(&src, source).unwrap();
    let out = vela(&[src.to_str().unwrap(), "-o", src.to_str().unwrap()]);
    let kept = std::fs::read_to_string(&src).unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("would overwrite the input file"), "{}", stderr(&out));
    assert_eq!(kept, source);
}

#[test]
fn output_cannot_overwrite_a_module_of_the_program() {
    let dir = temp_dir("overwrite-module");
    let module = "task value() -> int\n    <- 1\nfi\n";
    std::fs::write(dir.join("numbers.vela"), module).unwrap();
    std::fs::write(dir.join("main.vela"), "include numbers\n\ntask main()\n    show(numbers.value())\nfi\n").unwrap();
    for args in [vec!["main.vela", "-o", "numbers.vela"], vec!["main.vela", "--emit-c", "-o", "./numbers.vela"]] {
        let out = Command::new(VELA).args(&args).current_dir(&dir).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{:?}", args);
        assert!(stderr(&out).contains("would overwrite a module the program includes"), "{:?}: {}", args, stderr(&out));
        assert_eq!(std::fs::read_to_string(dir.join("numbers.vela")).unwrap(), module, "{:?}", args);
    }
    let out = Command::new(VELA).args(["main.vela", "--emit-c", "-o", "main.vela"]).current_dir(&dir).output().unwrap();
    assert!(stderr(&out).contains("would overwrite the input file"), "{}", stderr(&out));
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn an_output_that_cannot_be_written_is_reported_before_compiling() {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir("read-only-output");
    let exe = dir.join("hello");
    std::fs::write(&exe, "old").unwrap();
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o444)).unwrap();
    // Root may write a read-only file anyway.
    if std::fs::OpenOptions::new().write(true).open(&exe).is_err() {
        let out = vela(&[&example("hello"), "-o", exe.to_str().unwrap()]);
        assert_eq!(out.status.code(), Some(1));
        let err = stderr(&out);
        assert!(err.starts_with("error: cannot write the executable:") && err.contains("Permission denied"), "{}", err);
        assert!(!err.contains("C compilation failed"), "{}", err);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_module_reached_through_a_folder_above_is_read_once() {
    let dir = temp_dir("climb-back");
    let app = dir.join("app");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(app.join("shapes.vela"), "shape Point\n    x: int\nfi\n\ntask origin() -> Point\n    <- Point { x: 7 }\nfi\n").unwrap();
    std::fs::write(app.join("maker.vela"), "include ../app/shapes\n\ntask make() -> shapes.Point\n    <- shapes.origin()\nfi\n").unwrap();
    std::fs::write(app.join("main.vela"), "include maker\ninclude shapes\n\ntask main()\n    fixed p: shapes.Point = maker.make()\n    show(p.x)\nfi\n").unwrap();
    let out = Command::new(VELA).args(["main.vela", "-o", "main"]).current_dir(&app).output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    let run = Command::new(app.join("main")).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), "7\n");
    std::fs::write(app.join("twice.vela"), "include ../app/shapes\ninclude shapes => other\n\ntask main()\nfi\n").unwrap();
    let out = Command::new(VELA).args(["twice.vela", "--check"]).current_dir(&app).output().unwrap();
    assert!(stderr(&out).starts_with("twice.vela:2:9: error: this module is already included at 1:16"), "{}", stderr(&out));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cc_may_include_arguments() {
    let dir = temp_dir("cc-args");
    let exe = dir.join("hello");
    let cc = std::env::var("CC").unwrap_or_default();
    let cc = if cc.trim().is_empty() { "cc".to_string() } else { cc };
    for cc_value in [format!("{} -DVELA_UNUSED_MACRO=1", cc), String::new()] {
        let out = Command::new(VELA)
            .args([&example("hello"), "-o", exe.to_str().unwrap()])
            .env("CC", &cc_value)
            .output()
            .unwrap();
        assert!(out.status.success(), "CC={:?}: {}", cc_value, stderr(&out));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
fn c_compiler_arguments(test: &str, extra: &[&str], cc_args: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir(test);
    let log = dir.join("args");
    let script = dir.join("cc.sh");
    let real = std::env::var("CC").ok().filter(|cc| !cc.trim().is_empty()).unwrap_or_else(|| "cc".to_string());
    std::fs::write(&script, format!("#!/bin/sh\necho \"$@\" > '{}'\nexec {} \"$@\"\n", log.display(), real)).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let exe = dir.join("hello");
    let hello = example("hello");
    let mut args = vec![hello.as_str(), "-o", exe.to_str().unwrap()];
    args.extend(extra);
    let out = Command::new(VELA).args(&args).env("CC", format!("{} {}", script.display(), cc_args)).output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(String::from_utf8_lossy(&out.stdout), format!("compiled: {}\n", exe.display()));
    let written = std::fs::read_to_string(&log).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    written
}

#[test]
#[cfg(unix)]
fn quick_builds_without_optimizing_the_c() {
    let optimized = c_compiler_arguments("quick-default", &[], "");
    assert!(optimized.contains("-O2") && !optimized.contains("-O0"), "{}", optimized);
    let quick = c_compiler_arguments("quick", &["--quick"], "-O3");
    let levels: Vec<&str> = quick.split_whitespace().filter(|word| word.starts_with("-O")).collect();
    assert_eq!(levels, ["-O2", "-O3", "-O0"], "{}", quick);
}

#[test]
fn a_passed_decorator_failure_is_a_notice_unless_built_without_them() {
    let dir = temp_dir("notices");
    let source = dir.join("notices.vela");
    std::fs::write(
        &source,
        "task route(f: (int) -> int, path: text) -> nothing ~ text\n    <- fail \"no path\"\nfi\n\n$route(\"\")?\ntask home(n: int) -> int\n    <- n\nfi\n\ntask main()\n    show(\"main\")\nfi\n",
    )
    .unwrap();
    for (flags, notice) in [(vec![], "vela: decorator 'route' failed on task 'home', and the program goes on: no path\n"), (vec!["--no-notices"], "")] {
        let exe = dir.join("notices");
        let mut args = vec![source.to_str().unwrap(), "-o", exe.to_str().unwrap()];
        args.extend(flags);
        let out = vela(&args);
        assert!(out.status.success(), "{}", stderr(&out));
        let run = Command::new(&exe).output().unwrap();
        assert!(run.status.success());
        assert_eq!(String::from_utf8_lossy(&run.stdout), "main\n");
        assert_eq!(String::from_utf8_lossy(&run.stderr), notice);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_notice_names_tasks_by_their_modules_and_writes_all_of_the_error() {
    let dir = temp_dir("notice-names");
    std::fs::create_dir_all(dir.join("lib")).unwrap();
    std::fs::write(
        dir.join("lib/web.vela"),
        "task route(f: (int) -> int, path: text) -> nothing ~ text\n    <- fail \"no\\0path\"\nfi\n\n$route(\"\")?\ntask home(n: int) -> int\n    <- n\nfi\n",
    )
    .unwrap();
    let source = dir.join("names.vela");
    std::fs::write(
        &source,
        "include lib/web => w (route => rt)\n\n$rt(\"\")?\ntask home(n: int) -> int\n    <- n\nfi\n\ntask main()\n    show(\"main\")\nfi\n",
    )
    .unwrap();
    let exe = dir.join("names");
    let out = vela(&[source.to_str().unwrap(), "-o", exe.to_str().unwrap()]);
    assert!(out.status.success(), "{}", stderr(&out));
    let run = Command::new(&exe).output().unwrap();
    assert!(run.status.success());
    let notices = String::from_utf8_lossy(&run.stderr).into_owned();
    let mut lines: Vec<&str> = notices.lines().collect();
    lines.sort_unstable();
    assert_eq!(
        lines,
        [
            "vela: decorator 'web.route' failed on task 'home', and the program goes on: no\0path",
            "vela: decorator 'web.route' failed on task 'web.home', and the program goes on: no\0path",
        ]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn nul_character_is_reported() {
    let dir = temp_dir("nul");
    let src = dir.join("nul.vela");
    std::fs::write(&src, "task main()\n    show(1)\0\nfi\n").unwrap();
    let out = vela(&[src.to_str().unwrap(), "--emit-c"]);
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(out.status.code(), Some(1));
    let first = stderr(&out).lines().next().unwrap_or_default().to_string();
    assert_eq!(first, format!("{}:2:12: error: unexpected character '\\0'", src.display()));
}

#[test]
fn emit_c_writes_to_the_output_file() {
    let dir = temp_dir("emit-c-file");
    let c_file = dir.join("hello.c");
    let out = vela(&[&example("hello"), "--emit-c", "-o", c_file.to_str().unwrap()]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(out.stdout.is_empty());
    assert!(std::fs::read_to_string(&c_file).unwrap().contains("int main(void)"));

    let input = dir.join("hello.vela");
    std::fs::copy(example("hello"), &input).unwrap();
    let out = vela(&[input.to_str().unwrap(), "--emit-c", "-o", input.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("would overwrite the input file"), "{}", stderr(&out));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_file_named_like_an_option_follows_a_double_dash() {
    let dir = temp_dir("double-dash");
    std::fs::copy(example("hello"), dir.join("-x.vela")).unwrap();
    let out = Command::new(VELA).current_dir(&dir).args(["--emit-c", "--", "-x.vela"]).output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    // An output starting with `-` isn't read as a C compiler option.
    let out = Command::new(VELA).current_dir(&dir).args(["-o", "-lm", "--", "-x.vela"]).output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(dir.join("-lm").is_file());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_output_in_a_missing_folder_is_reported_before_compiling() {
    let dir = temp_dir("missing-folder");
    let output = dir.join("nowhere").join("hello");
    let out = vela(&[&example("hello"), "-o", output.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    assert!(err.starts_with("error: cannot write the executable: the folder"), "{}", err);
    assert!(!err.contains("C compilation failed"), "{}", err);
    let out = vela(&[&example("hello"), "-o", dir.to_str().unwrap()]);
    assert!(stderr(&out).contains("is a folder"), "{}", stderr(&out));
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(target_os = "linux")]
#[test]
fn a_failed_write_to_standard_output_is_an_error_not_a_crash() {
    let full = std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap();
    let out = Command::new(VELA).args([&example("hello"), "--emit-c"]).stdout(full).output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).starts_with("error: cannot write output:"), "{}", stderr(&out));
}

#[test]
fn version_is_an_option_like_the_others() {
    let out = vela(&[&example("hello"), "--bogus", "--version"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(out.stdout.is_empty());
    // After -o, `--version` is the output's name.
    let dir = temp_dir("version-output");
    let out = Command::new(VELA).args([&example("hello"), "-o", "--version"]).current_dir(&dir).output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(dir.join("--version").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wrong_argument_combinations_are_rejected() {
    for (args, message) in [
        (vec![example("hello"), "--emit-c".to_string(), "--check".to_string()], "error: --emit-c and --check can't be used together"),
        (vec![example("hello"), "--quick".to_string(), "--emit-c".to_string()], "error: --quick builds an executable faster, and --emit-c builds none"),
        (vec![example("hello"), "--check".to_string(), "--quick".to_string()], "error: --quick builds an executable faster, and --check builds none"),
        (vec![example("hello"), "--check".to_string(), "--no-notices".to_string()], "error: --no-notices changes the program built, and --check builds none"),
        (vec![example("hello"), "-o".to_string(), "a".to_string(), "-o".to_string(), "b".to_string()], "error: -o given more than once"),
        (vec![example("hello"), example("fib")], "error: only one input file is allowed"),
        (vec![example("hello"), "--".to_string(), example("fib")], "error: only one input file is allowed"),
    ] {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = vela(&args);
        assert_eq!(out.status.code(), Some(2), "{:?}: {}", args, stderr(&out));
        assert!(stderr(&out).starts_with(message), "{:?}: {}", args, stderr(&out));
        assert!(stderr(&out).contains("usage: vela"), "{}", stderr(&out));
    }
}

#[test]
fn short_help_and_the_exact_version() {
    let out = vela(&["-h"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("usage: vela"));
    let out = vela(&["--version"]);
    assert_eq!(String::from_utf8_lossy(&out.stdout), format!("vela {}\n", env!("CARGO_PKG_VERSION")));
}

#[test]
fn emitted_c_into_a_missing_folder_is_an_error() {
    let out = vela(&[&example("hello"), "--emit-c", "-o", "/nonexistent-vela-folder/hello.c"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).starts_with("error: cannot write '/nonexistent-vela-folder/hello.c':"), "{}", stderr(&out));
}

#[cfg(target_os = "linux")]
#[test]
fn help_and_version_written_to_a_full_disk_are_errors() {
    for flag in ["--help", "--version"] {
        let full = std::fs::OpenOptions::new().write(true).open("/dev/full").unwrap();
        let out = Command::new(VELA).arg(flag).stdout(full).output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{}", flag);
        assert!(stderr(&out).starts_with("error: cannot write output:"), "{}: {}", flag, stderr(&out));
    }
}

#[cfg(unix)]
#[test]
fn a_build_folder_that_cannot_be_made_is_an_error() {
    let dir = temp_dir("no-tmp");
    let out = Command::new(VELA).args([&example("hello"), "-o", dir.join("hello").to_str().unwrap()]).env("TMPDIR", "/nonexistent-vela-tmp").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).starts_with("error: cannot create build directory:"), "{}", stderr(&out));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_default_output_is_a_out() {
    let dir = temp_dir("a-out");
    let out = Command::new(VELA).arg(example("hello")).current_dir(&dir).output().unwrap();
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "compiled: a.out\n");
    assert!(dir.join("a.out").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_mistake_is_reported_and_too_many_are_counted() {
    let dir = temp_dir("many-errors");
    let file = dir.join("many.vela");
    std::fs::write(&file, "task main()\n    show(a)\n    show(b)\n    show(c)\nfi\n").unwrap();
    let out = vela(&[file.to_str().unwrap(), "--check"]);
    assert_eq!(out.status.code(), Some(1));
    let shown = stderr(&out);
    for (line, name) in [(2, "a"), (3, "b"), (4, "c")] {
        assert!(shown.contains(&format!("{}:{}: error: unknown variable '{}'", line, 10, name)), "{}", shown);
    }
    assert_eq!(shown.matches("error:").count(), 3, "{}", shown);

    let many: String = (0..vela::driver::MAX_SHOWN + 2).map(|i| format!("    show(v{})\n", i)).collect();
    std::fs::write(&file, format!("task main()\n{}fi\n", many)).unwrap();
    let out = vela(&[file.to_str().unwrap(), "--check"]);
    let shown = stderr(&out);
    assert_eq!(shown.matches("error: unknown variable").count(), vela::driver::MAX_SHOWN, "{}", shown);
    assert!(shown.ends_with("error: 2 more mistakes, not shown; fix these first and check again\n"), "{}", shown);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn check_reports_what_a_build_would() {
    let dir = temp_dir("check-errors");
    let invalid = dir.join("invalid.vela");
    std::fs::write(&invalid, "task main()\n    show(missing)\nfi\n").unwrap();
    let out = vela(&[invalid.to_str().unwrap(), "--check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("2:10: error: unknown variable 'missing'"), "{}", stderr(&out));
    assert!(out.stdout.is_empty());
    // A program without `main` can't be built, so --check rejects it too;
    // --emit-c still gives its C.
    let library = dir.join("library.vela");
    std::fs::write(&library, "task helper() -> int\n    <- 1\nfi\n").unwrap();
    let out = vela(&[library.to_str().unwrap(), "--check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).ends_with("error: program has no 'main' task\n"), "{}", stderr(&out));
    let out = vela(&[library.to_str().unwrap(), "--emit-c"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_c_compiler_failure_keeps_the_generated_c() {
    let dir = temp_dir("cc-fails");
    let exe = dir.join("hello");
    let out = Command::new(VELA).args([&example("hello"), "-o", exe.to_str().unwrap()]).env("CC", "false").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    let err = stderr(&out);
    let kept = err.trim_end().strip_suffix(')').and_then(|e| e.split_once("error: C compilation failed (generated C kept in ")).map(|(_, folder)| folder.to_string());
    let kept = kept.unwrap_or_else(|| panic!("{}", err));
    assert!(std::path::Path::new(&kept).is_dir(), "{}", kept);
    let _ = std::fs::remove_dir_all(&kept);
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn an_output_that_cant_be_written_is_reported_before_compiling() {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir("read-only-folder");
    let folder = dir.join("locked");
    std::fs::create_dir(&folder).unwrap();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    // Root can write anywhere, so there is nothing to test.
    let writable = std::fs::File::create(folder.join("probe")).is_ok();
    if !writable {
        let out = vela(&[&example("hello"), "-o", folder.join("hello").to_str().unwrap()]);
        assert_eq!(out.status.code(), Some(1));
        let err = stderr(&out);
        assert!(err.starts_with("error: cannot write the executable:"), "{}", err);
        assert!(!err.contains("C compilation failed"), "{}", err);
    }
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn modules_are_read_next_to_the_program() {
    let out = vela(&[&example("shop"), "--check"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let out = vela(&[&example("shop"), "--emit-c"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(String::from_utf8_lossy(&out.stdout).contains("vela_shop__1__cart__0__add("));

    let dir = temp_dir("modules");
    std::fs::create_dir_all(dir.join("parts")).unwrap();
    std::fs::write(dir.join("main.vela"), "include parts/lib\n\ntask main()\n    show(lib.twice(2))\nfi\n").unwrap();
    std::fs::write(dir.join("parts/lib.vela"), "task twice(n: int) -> int\n    <- n * \"2\"\nfi\n").unwrap();
    let main = dir.join("main.vela");
    let out = vela(&[main.to_str().unwrap(), "--check"]);
    assert_eq!(out.status.code(), Some(1));
    let module = dir.join("parts/lib.vela");
    assert_eq!(
        stderr(&out),
        format!("{}:2:10: error: arithmetic requires numeric operands\n 2 |     <- n * \"2\"\n   |          ^\n", module.display())
    );
    let _ = std::fs::remove_dir_all(&dir);
}

const WARNED: &str = "shape Point\n    x: int\nfi\n\ntask same(a: Point, fixed& b: Point) -> bool\n    <- a == b\nfi\n\ntask main()\n    fixed p = Point { x: 1 }\n    show(same(p, &p))\nfi\n";

#[test]
fn warnings_go_to_stderr_and_the_program_still_builds() {
    let dir = temp_dir("warned");
    let input = dir.join("warned.vela");
    std::fs::write(&input, WARNED).unwrap();
    let input = input.to_str().unwrap();
    let wanted = format!("{}:6:8: warning: '==' compares Point by where it is, and 'a' is a parameter, given as the compiler chose", input);

    let out = vela(&[input, "--check"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stderr(&out).starts_with(&wanted), "{}", stderr(&out));
    assert!(stderr(&out).contains(" 6 |     <- a == b\n   |        ^"), "{}", stderr(&out));
    assert_eq!(stderr(&out).matches(": warning: ").count(), 1, "{}", stderr(&out));

    let out = vela(&[input, "--emit-c"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stderr(&out).starts_with(&wanted), "{}", stderr(&out));
    assert!(String::from_utf8_lossy(&out.stdout).contains("int main"), "the C is still written");

    let exe = dir.join("warned");
    let out = vela(&[input, "-o", exe.to_str().unwrap()]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert!(stderr(&out).starts_with(&wanted), "{}", stderr(&out));
    let run = Command::new(&exe).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), "false\n");

    std::fs::write(dir.join("said.vela"), WARNED.replace("same(a: Point", "same(fixed a: Point")).unwrap();
    let out = vela(&[dir.join("said.vela").to_str().unwrap(), "--check"]);
    assert!(out.status.success() && out.stderr.is_empty(), "{}", stderr(&out));
    std::fs::write(dir.join("broken.vela"), WARNED.replace("show(same(p, &p))", "show(same(p, &p), missing)")).unwrap();
    let out = vela(&[dir.join("broken.vela").to_str().unwrap(), "--check"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains(": error: unknown variable 'missing'") && !stderr(&out).contains(": warning: "), "{}", stderr(&out));
}

const REPEATED: &str = "task grown(flex xs: [int]@r, r: region)\n    xs.add(1)\n    xs.add(2)\n    xs.del(0)\n    xs.del(0)\nfi\n\ntask main()\n    region r default\n    flex ys = [1, ...]\n    grown(ys, r)\n    show(ys.len)\nfi\n";

#[test]
fn a_rule_that_warns_once_holds_back_its_repeats_until_asked() {
    let dir = temp_dir("repeated");
    let input = dir.join("repeated.vela");
    std::fs::write(&input, REPEATED).unwrap();
    let input = input.to_str().unwrap();

    let out = vela(&[input, "--check"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stderr(&out).matches(": warning: ").count(), 2, "{}", stderr(&out));
    assert!(stderr(&out).contains(&format!("{}:2:8: warning: 'xs' is the task's own copy of the caller's slice, and an 'add'", input)), "{}", stderr(&out));
    assert!(stderr(&out).contains(&format!("{}:4:8: warning: 'xs' is the task's own copy of the caller's slice, and a 'del'", input)), "{}", stderr(&out));

    let out = vela(&[input, "--check", "--repeat-warnings"]);
    assert!(out.status.success(), "{}", stderr(&out));
    let lines: Vec<String> = stderr(&out).lines().filter(|line| line.contains(": warning: ")).map(|line| line.split(": warning: ").next().unwrap().to_string()).collect();
    let wanted: Vec<String> = [2, 3, 4, 5].iter().map(|line| format!("{}:{}:8", input, line)).collect();
    assert_eq!(lines, wanted, "{}", stderr(&out));

    let exe = dir.join("repeated");
    let out = vela(&[input, "-o", exe.to_str().unwrap(), "--repeat-warnings"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(stderr(&out).matches(": warning: ").count(), 4, "{}", stderr(&out));
    let run = Command::new(&exe).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), "1\n");
    let out = vela(&[input, "--emit-c", "--repeat-warnings"]);
    assert!(out.status.success() && stderr(&out).matches(": warning: ").count() == 4, "{}", stderr(&out));

    let chars = dir.join("chars.vela");
    std::fs::write(&chars, "task main()\n    flex a = ['a', 'b']\n    flex b = ['c', 'd']\n    a[0] = b[0]\nfi\n").unwrap();
    let chars = chars.to_str().unwrap();
    let out = vela(&[chars, "--check"]);
    assert_eq!(stderr(&out).matches(": warning: ").count(), 1, "{}", stderr(&out));
    let out = vela(&[chars, "--check", "--repeat-warnings"]);
    assert_eq!(stderr(&out).matches(": warning: ").count(), 2, "{}", stderr(&out));

    let out = vela(&["--help"]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("[--repeat-warnings]"));
}

#[test]
fn sys_module_forwards_args_reads_env_and_exits() {
    let dir = temp_dir("sys-mod");
    let src = dir.join("sys_prog.vela");
    let exe = dir.join("sys_prog");
    std::fs::write(
        &src,
        "include std/sys\n\ntask main()\n    region r default\n    fixed a = sys.args(r)\n    show(\"argc=\", a.len)\n    each i in 1..a.len\n        show(\"arg=\", a[i])\n    fi\n    when sys.env(\"VELA_TEST_VAL\", r) is {v}\n        show(\"val=\", v)\n    fi\n    when sys.env(\"VELA_TEST_EMPTY\", r) is {v}\n        show(\"empty=\", v.len)\n    fi\n    sys.exit(42)\nfi\n",
    )
    .unwrap();
    let out = vela(&[src.to_str().unwrap(), "-o", exe.to_str().unwrap()]);
    assert!(out.status.success(), "{}", stderr(&out));

    let run = Command::new(&exe)
        .args(["alpha", "beta"])
        .env("VELA_TEST_VAL", "hello")
        .env("VELA_TEST_EMPTY", "")
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(42));
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "argc=3\narg=alpha\narg=beta\nval=hello\nempty=0\n"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn run_subcommand_executes_and_forwards_args_and_exit_code() {
    let dir = temp_dir("run-subcmd");
    let src = dir.join("prog.vela");
    std::fs::write(
        &src,
        "include std/sys\n\ntask main()\n    region r default\n    fixed a = sys.args(r)\n    each i in 1..a.len\n        show(a[i])\n    fi\n    when a.len > 1 and a[1] == \"--fail\"\n        sys.exit(7)\n    fi\nfi\n",
    )
    .unwrap();

    let out = vela(&["run", src.to_str().unwrap(), "--port", "8080", "--quick"]);
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "--port\n8080\n--quick\n");

    let out = vela(&["run", "--release", src.to_str().unwrap(), "--", "--fail"]);
    assert_eq!(out.status.code(), Some(7));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "--fail\n");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_subcommand_isolates_assert_traps_and_failures() {
    let dir = temp_dir("test-subcmd");
    let test_file = dir.join("math_test.vela");
    let helper_file = dir.join("plain.vela");
    let comment_file = dir.join("comment_test.vela");
    std::fs::write(
        &test_file,
        "include std/collections\ninclude std/random\ninclude std/txt\n\nkind TestErr\n    Bad\nfi\n\ntask main()\n    show(\"should not run\")\nfi\n\n#test\ntask pass_ok()\n    assert 1 + 1 == 2\n    region r default\n    assert txt.repeat(\"ab\", 3, r) == \"ababab\"\n    flex first_rng = random.Rng.new(42)\n    fixed want = first_rng.next_int(1, 1000)\n    each k in 0..70\n        flex tmp = random.Rng.new(999 + k)\n        assert tmp.next_int(1, 10) >= 1\n    fi\n    flex dup = random.Rng.new(42)\n    assert dup.next_int(1, 1000) == want\n    assert first_rng.next_int(1, 1000) == dup.next_int(1, 1000)\n    flex big = new [int]() at r\n    each i in 0..64\n        big.add(64 - i)\n    fi\n    collections.sort(big)\n    each i in 0..64\n        assert big[i] == i + 1\n    fi\nfi\n\n#test\ntask trap_fail()\n    assert 1 == 2, \"math broke\"\nfi\n\n#test\ntask err_fail() -> nothing ~ text\n    <- fail \"bad input\"\nfi\n\n#test\ntask custom_err_fail() -> nothing ~ TestErr\n    <- fail TestErr.Bad\nfi\n",
    )
    .unwrap();
    std::fs::write(&helper_file, "; comment mentioning #test\ntask helper()\nfi\n").unwrap();
    std::fs::write(&comment_file, "#test ; inline comment\ntask comment_ok()\n    assert true\nfi\n")
        .unwrap();

    let out = vela(&["test", test_file.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let err = stderr(&out);
    assert!(stdout.contains("running 4 tests"), "stdout={}\nstderr={}", stdout, err);
    assert!(stdout.contains("test pass_ok ... ok"), "{}", stdout);
    assert!(stdout.contains("test trap_fail ... FAILED"), "{}", stdout);
    assert!(stdout.contains("test err_fail ... FAILED"), "{}", stdout);
    assert!(stdout.contains("test custom_err_fail ... FAILED"), "{}", stdout);
    assert!(stdout.contains("test result: FAILED. 1 passed; 3 failed"), "{}", stdout);
    assert!(!stdout.contains("should not run"), "{}", stdout);
    assert!(err.contains("math broke"), "{}", err);
    assert!(err.contains("bad input"), "{}", err);
    assert!(err.contains("Bad"), "{}", err);

    let out = vela(&["test", dir.to_str().unwrap(), "--filter", "pass_ok"]);
    assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), stderr(&out));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("running 1 test"), "{}", stdout);
    assert!(stdout.contains("pass_ok ... ok"), "{}", stdout);
    assert!(stdout.contains("test result: ok. 1 passed; 0 failed"), "{}", stdout);

    let out = vela(&["test", dir.to_str().unwrap(), "--filter", "comment_ok"]);
    assert!(out.status.success(), "{}{}", String::from_utf8_lossy(&out.stdout), stderr(&out));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("running 1 test"), "{}", stdout);
    assert!(stdout.contains("comment_ok ... ok"), "{}", stdout);
    assert!(stdout.contains("test result: ok. 1 passed; 0 failed"), "{}", stdout);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sys_flag_parses_typed_flags_defaults_plan_b_and_similars() {
    let dir = temp_dir("sys-flags");
    let src = dir.join("flags.vela");
    let exe = dir.join("flags");
    std::fs::write(
        &src,
        "include std/sys\n\n\
task run_scalars() -> int ~ sys.CliFlagParseError\n\
    fixed age = sys.flag(\"age\", 18)!\n\
    fixed req = sys.flag<int>(\"req\")!\n\
    fixed opt = sys.flag(\"opt\") { 7 }\n\
    fixed rounded = sys.flag(\"round\", 10, true) { 0 }\n\
    fixed ratio = sys.flag<float>(\"ratio\", 1.5)\n\
    fixed ratio_ok = match ratio\n\
        case {v} = v\n\
        case failure _ = -1.0\n\
    fi\n\
    fixed ratio_sim = sys.flag(\"ratio\", 0.0, true)!\n\
    fixed enabled = sys.flag(\"enabled\", false, true)!\n\
    show(\"age=\", age)\n\
    show(\"req=\", req)\n\
    show(\"opt=\", opt)\n\
    show(\"rounded=\", rounded)\n\
    show(\"ratio_strict=\", ratio_ok)\n\
    show(\"ratio_sim=\", ratio_sim)\n\
    show(\"enabled=\", enabled)\n\
    <- age + req\n\
fi\n\n\
task run_text(r: region) -> nothing ~ sys.CliFlagParseError\n\
    fixed label = sys.flag(\"--label\", \"none\", false, r)!\n\
    fixed plain_label = sys.flag(\"label\", \"plain-none\")@r!\n\
    show(\"--label=\", label)\n\
    show(\"label=\", plain_label)\n\
fi\n\n\
task main()\n\
    fixed sum = run_scalars() {\n\
        failure err\n\
            show(\"err=\", err)\n\
            -1\n\
    }\n\
    show(\"sum=\", sum)\n\
    region r default\n\
    when sys.cwd() is {dir}\n\
        show(\"cwd_ok=\", dir.len > 0)\n\
    else\n\
        show(\"cwd_ok=false\")\n\
    fi\n\
    run_text(r) {\n\
        failure err\n\
            show(\"text_err=\", err)\n\
    }\n\
fi\n",
    )
    .unwrap();

    let out = vela(&[src.to_str().unwrap(), "-o", exe.to_str().unwrap()]);
    assert!(out.status.success(), "{}", stderr(&out));

    // Case 1: full valid values with exact --label vs label, repeated flag (last wins), spaces in value, similars enabled
    let run1 = Command::new(&exe)
        .args([
            "req=5",
            "req=12",
            "round=3.6",
            "ratio=4",
            "enabled=YES",
            "--label=hello world",
            "label=other",
        ])
        .output()
        .unwrap();
    assert!(run1.status.success(), "{}", String::from_utf8_lossy(&run1.stderr));
    assert_eq!(
        String::from_utf8_lossy(&run1.stdout),
        "age=18\nreq=12\nopt=7\nrounded=4\nratio_strict=-1\nratio_sim=4\nenabled=true\nsum=30\ncwd_ok=true\n--label=hello world\nlabel=other\n"
    );

    // Case 2: mandatory flag missing -> NotPassed, Plan B still works after failure
    let run2 = Command::new(&exe).args(["age=20"]).output().unwrap();
    assert!(run2.status.success());
    assert_eq!(
        String::from_utf8_lossy(&run2.stdout),
        "err=flag was not passed\nsum=-1\ncwd_ok=true\n--label=none\nlabel=plain-none\n"
    );

    // Case 3: unparseable round falls back to Plan B (0), not default (10)
    let run3 = Command::new(&exe)
        .args(["req=1", "round=bad", "ratio=2.5"])
        .output()
        .unwrap();
    assert!(run3.status.success());
    let stdout3 = String::from_utf8_lossy(&run3.stdout);
    assert!(stdout3.contains("rounded=0\n"), "{}", stdout3);
    assert!(stdout3.contains("ratio_strict=2.5\n"), "{}", stdout3);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sys_env_parsed_envs_and_os_envs_cover_dotenv_modes_and_priority() {
    let dir = temp_dir("sys-envs");
    let src = dir.join("envs.vela");
    let exe = dir.join("envs");
    let dotenv = dir.join("app.env");
    let bad_env = dir.join("bad.env");

    std::fs::write(
        &dotenv,
        "# config\nexport APP_HOST = \"127.0.0.1\" # local\nPORT=8080\nRATE=3.5\nVERBOSE=yes\nTAG=alpha\nOPT_SET=42\n",
    )
    .unwrap();
    std::fs::write(&bad_env, "NOT_A_VALID_LINE\n").unwrap();

    std::fs::write(
        &src,
        "include std/sys\n\n\
shape AppEnv\n\
    appHost: text\n\
    port: int\n\
    rate: float = 1.0\n\
    verbose: bool\n\
    missingWithDef: text = \"def_txt\"\n\
    optInt: maybe int\n\
    optSet: maybe int\n\
    optDefText: maybe text = \"hi\"\n\
    optNoneText: maybe text = none\n\
fi\n\n\
shape StrictEnv\n\
    tag: text\n\
    fromOs: text\n\
fi\n\n\
task load_dotenv(path: text@r, r: region default) -> nothing ~ sys.EnvsFailure\n\
    fixed cfg: AppEnv@r = sys.envs(sys.EnvNameCastModes.CAMELCASE, path, false, true, true)!\n\
    show(\"host=\", cfg.appHost, \" port=\", cfg.port, \" rate=\", cfg.rate, \" verbose=\", cfg.verbose, \" def=\", cfg.missingWithDef)\n\
    when cfg.optInt is none\n\
        show(\"optInt=none\")\n\
    else\n\
        show(\"optInt=some\")\n\
    fi\n\
    when cfg.optSet is {v}\n\
        show(\"optSet=\", v)\n\
    fi\n\
    when cfg.optDefText is {v}\n\
        show(\"optDefText=\", v)\n\
    fi\n\
    when cfg.optNoneText is none\n\
        show(\"optNoneText=none\")\n\
    fi\n\
fi\n\n\
task load_strict(path: text@r, use_os: bool, r: region default) -> text@r\n\
    fixed res = sys.envs<StrictEnv@r>(sys.EnvNameCastModes.CAMELCASE, path, use_os)\n\
    <- match res\n\
    case {v} = \"ok:\" + v.tag + \":\" + v.fromOs at r\n\
    case failure err = \"err:\" + err.str(r) at r\n\
    fi\n\
fi\n\n\
task main()\n\
    region r default\n\
    fixed argv = sys.args()\n\
    fixed p1 = argv[1]\n\
    load_dotenv(p1, r) {\n\
        failure err\n\
            show(\"dotenv_err=\", err.str(r))\n\
    }\n\
    show(\"strict_no_os=\", load_strict(p1, false, r))\n\
    show(\"strict_with_os=\", load_strict(p1, true, r))\n\
    fixed os_only = sys.os_envs<StrictEnv>(sys.EnvNameCastModes.CAMELCASE) {\n\
        failure _\n\
            StrictEnv { tag: \"err\", fromOs: \"err\" }\n\
    }\n\
    show(\"os_only=\", os_only.tag, \":\", os_only.fromOs)\n\
    fixed ep = sys.env_parsed<int>(\"PORT_ENV\", none, false, true) {\n\
        failure _\n\
            -1\n\
    }\n\
    show(\"env_parsed=\", ep)\n\
    fixed raw = sys.os_env(\"TAG\")\n\
    when raw is {v}\n\
        show(\"os_raw=\", v)\n\
    fi\n\
    fixed bad_path = argv[2]\n\
    show(\"bad_file=\", load_strict(bad_path, false, r))\n\
    show(\"missing_file=\", load_strict(\"no_such_file.env\", false, r))\n\
    show(\"missing_fallback=\", load_strict(\"no_such_file.env\", true, r))\n\
fi\n",
    )
    .unwrap();

    let out = vela(&[src.to_str().unwrap(), "-o", exe.to_str().unwrap()]);
    assert!(out.status.success(), "{}", stderr(&out));

    let run = Command::new(&exe)
        .args([dotenv.to_str().unwrap(), bad_env.to_str().unwrap()])
        .env("TAG", "from_os_tag")
        .env("FROM_OS", "os_val")
        .env("OPT_SET", "42")
        .env("PORT_ENV", " 9090 ")
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(
        stdout.contains("host=127.0.0.1 port=8080 rate=3.5 verbose=true def=def_txt\n"),
        "{}",
        stdout
    );
    assert!(stdout.contains("optInt=none\n"), "{}", stdout);
    assert!(stdout.contains("optSet=42\n"), "{}", stdout);
    assert!(stdout.contains("optDefText=hi\n"), "{}", stdout);
    assert!(stdout.contains("optNoneText=none\n"), "{}", stdout);
    assert!(stdout.contains("strict_no_os=err:missing required environment field\n"), "{}", stdout);
    // `.env` has TAG=alpha which must override OS TAG=from_os_tag; FROM_OS comes from OS.
    assert!(stdout.contains("strict_with_os=ok:alpha:os_val\n"), "{}", stdout);
    assert!(stdout.contains("os_only=from_os_tag:os_val\n"), "{}", stdout);
    assert!(stdout.contains("env_parsed=9090\n"), "{}", stdout);
    assert!(stdout.contains("os_raw=from_os_tag\n"), "{}", stdout);
    assert!(stdout.contains("bad_file=err:invalid line in .env file\n"), "{}", stdout);
    assert!(stdout.contains("missing_file=err:.env file not found\n"), "{}", stdout);
    assert!(stdout.contains("missing_fallback=ok:from_os_tag:os_val\n"), "{}", stdout);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sys_parse_rejects_invalid_generic_targets() {
    let dir = temp_dir("sys-invalid");
    let bad_flag = dir.join("bad_flag.vela");
    let bad_shape = dir.join("bad_shape.vela");
    std::fs::write(
        &bad_flag,
        "include std/sys\nshape S\n    x: int\nfi\ntask run() -> S ~ sys.CliFlagParseError\n    <- sys.flag<S>(\"x\")!\nfi\ntask main()\nfi\n",
    )
    .unwrap();
    std::fs::write(
        &bad_shape,
        "include std/sys\nshape Bad\n    xs: [int]\nfi\ntask run(r: region) -> Bad@r ~ sys.EnvsFailure\n    <- sys.envs<Bad@r>()!\nfi\ntask main()\nfi\n",
    )
    .unwrap();
    let out1 = vela(&[bad_flag.to_str().unwrap(), "--check"]);
    assert!(!out1.status.success());
    let err1 = stderr(&out1);
    assert!(err1.contains("expects a number, 'bool', 'char', or 'text' as 'T'"), "{}", err1);

    let out2 = vela(&[bad_shape.to_str().unwrap(), "--check"]);
    assert!(!out2.status.success());
    let err2 = stderr(&out2);
    assert!(err2.contains("does not support"), "{}", err2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rejects_zero_step_and_stepped_slices() {
    let dir = temp_dir("bad-ranges");
    let zero_step = dir.join("zero_step.vela");
    let stepped_slice = dir.join("stepped_slice.vela");
    std::fs::write(
        &zero_step,
        "task main()\n    each i in 0..0..5\n        show(i)\n    fi\nfi\n",
    )
    .unwrap();
    std::fs::write(
        &stepped_slice,
        "task main()\n    fixed xs = [1, 2, 3, 4, 5]\n    fixed ys = xs[0..2..4]\n    show(ys.len)\nfi\n",
    )
    .unwrap();

    let out1 = vela(&[zero_step.to_str().unwrap(), "--check"]);
    assert!(!out1.status.success());
    let out2 = vela(&[stepped_slice.to_str().unwrap(), "--check"]);
    assert!(!out2.status.success());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn sys_flags_all_scalar_types_and_all_cast_modes_matrix() {
    let dir = temp_dir("sys-matrix");
    let src = dir.join("matrix.vela");
    let exe = dir.join("matrix");
    let env_file = dir.join("cast_modes.env");

    std::fs::write(
        &env_file,
        "exactKey=raw_ok\n\
         upper_val=UP\n\
         LOWER_VAL=lo\n\
         APP_PORT=7070\n\
         APP_NAME=vela_app\n\
         USERS=4096\n\
         RETRY_LIMIT=5\n",
    )
    .unwrap();

    std::fs::write(
        &src,
        "include std/sys\n\n\
shape ExactShape\n\
    exactKey: text\n\
fi\n\
shape UpperShape\n\
    UPPER_VAL: text\n\
fi\n\
shape LowerShape\n\
    lower_val: text\n\
fi\n\
shape CamelShape\n\
    appPort: int\n\
fi\n\
shape PascalShape\n\
    AppName: text\n\
fi\n\
shape CapitalShape\n\
    Users: int\n\
fi\n\
shape SnakeShape\n\
    retry_limit: int\n\
fi\n\n\
task run_checks(env_path: text@r, r: region default) -> nothing ~ sys.EnvsFailure\n\
    fixed i8v = sys.flag<int8>(\"i8\", int8(0)) { int8(-99) }\n\
    fixed i16v = sys.flag<int16>(\"i16\", int16(0)) { int16(0) }\n\
    fixed i32v = sys.flag<int32>(\"i32\", int32(0)) { int32(0) }\n\
    fixed u8v = sys.flag<unit>(\"u8\", unit(0)) { unit(0) }\n\
    fixed u16v = sys.flag<uint16>(\"u16\", uint16(0)) { uint16(0) }\n\
    fixed u32v = sys.flag<uint32>(\"u32\", uint32(0)) { uint32(0) }\n\
    fixed u64v = sys.flag<uint64>(\"u64\", uint64(0)) { uint64(0) }\n\
    fixed f32v = sys.flag<float32>(\"f32\", float32(0.0)) { float32(0.0) }\n\
    fixed chv = sys.flag<char>(\"ch\", 'a') { '!' }\n\
    fixed msg = sys.flag(\"msg\", \"def\")@r { \"bad\" }\n\
    show(\"scalars=\", i8v, \",\", i16v, \",\", i32v, \",\", u8v, \",\", u16v, \",\", u32v, \",\", u64v, \",\", f32v, \",\", chv)\n\
    show(\"msg=\", msg)\n\n\
    fixed c_none: ExactShape@r = sys.envs(sys.EnvNameCastModes.NONE, env_path)!\n\
    fixed c_up: UpperShape@r = sys.envs(sys.EnvNameCastModes.UPPERCASE, env_path)!\n\
    fixed c_lo: LowerShape@r = sys.envs(sys.EnvNameCastModes.LOWERCASE, env_path)!\n\
    fixed c_cam: CamelShape = sys.envs(sys.EnvNameCastModes.CAMELCASE, env_path)!\n\
    fixed c_pas: PascalShape@r = sys.envs(sys.EnvNameCastModes.PASCALCASE, env_path)!\n\
    fixed c_cap: CapitalShape = sys.envs(sys.EnvNameCastModes.CAPITALCASE, env_path)!\n\
    fixed c_snk: SnakeShape = sys.envs(sys.EnvNameCastModes.SNAKE_CASE, env_path)!\n\
    show(\"casts=\", c_none.exactKey, \",\", c_up.UPPER_VAL, \",\", c_lo.lower_val, \",\", c_cam.appPort, \",\", c_pas.AppName, \",\", c_cap.Users, \",\", c_snk.retry_limit)\n\
fi\n\n\
task main()\n\
    region r default\n\
    fixed argv = sys.args()\n\
    run_checks(argv[1], r) {\n\
        failure err\n\
            show(\"err=\", err)\n\
    }\n\
fi\n",
    )
    .unwrap();

    let out = vela(&[src.to_str().unwrap(), "-o", exe.to_str().unwrap()]);
    assert!(out.status.success(), "{}", stderr(&out));

    // Run 1: valid typed scalars + quoted value with spaces and '=' + all 7 cast modes
    let run1 = Command::new(&exe)
        .args([
            env_file.to_str().unwrap(),
            "i8=-120",
            "i16=32000",
            "i32=-100000",
            "u8=250",
            "u16=65000",
            "u32=4000000",
            "u64=9000000000",
            "f32=1.25",
            "ch=Z",
            "msg=hello world = ok",
        ])
        .output()
        .unwrap();
    assert!(run1.status.success(), "{}", String::from_utf8_lossy(&run1.stderr));
    let stdout1 = String::from_utf8_lossy(&run1.stdout);
    assert!(
        stdout1.contains("scalars=-120,32000,-100000,250,65000,4000000,9000000000,1.25,Z\n"),
        "{}",
        stdout1
    );
    assert!(stdout1.contains("msg=hello world = ok\n"), "{}", stdout1);
    assert!(
        stdout1.contains("casts=raw_ok,UP,lo,7070,vela_app,4096,5\n"),
        "{}",
        stdout1
    );

    // Run 2: out-of-range int8 (300) triggers Plan B fallback (-99), multi-char flag triggers Plan B ('!') via `vela run`
    let run2 = vela(&[
        "run",
        src.to_str().unwrap(),
        "--",
        env_file.to_str().unwrap(),
        "i8=300",
        "ch=ab",
    ]);
    assert!(run2.status.success(), "{}", stderr(&run2));
    let stdout2 = String::from_utf8_lossy(&run2.stdout);
    assert!(
        stdout2.contains("scalars=-99,0,0,0,0,0,0,0,!\n"),
        "{}",
        stdout2
    );
    assert!(stdout2.contains("msg=def\n"), "{}", stdout2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cc_flag_overrides_c_compiler_and_validates_conflicts() {
    let dir = temp_dir("cc_flag");
    let src = dir.join("hello.vela");
    let exe = dir.join("hello");
    std::fs::write(&src, "task main()\n    show(\"ok\")\nfi\n").unwrap();

    // Missing, empty, duplicate, and conflicting uses are rejected with exit code 2.
    for args in [
        vec![src.to_str().unwrap(), "--cc"],
        vec![src.to_str().unwrap(), "--cc", "   "],
        vec![src.to_str().unwrap(), "--cc", "cc", "--cc", "cc"],
        vec![src.to_str().unwrap(), "--cc", "cc", "--check"],
        vec![src.to_str().unwrap(), "--cc", "cc", "--emit-c"],
        vec!["run", "--cc", "   ", src.to_str().unwrap()],
        vec!["test", "--cc"],
    ] {
        let out = vela(&args);
        assert_eq!(out.status.code(), Some(2), "args={:?} stderr={}", args, stderr(&out));
    }

    // Build and run both honor `--cc` (a nonexistent binary proves it was actually used).
    let missing_build = vela(&[src.to_str().unwrap(), "-o", exe.to_str().unwrap(), "--cc", "vela-no-such-cc"]);
    assert_eq!(missing_build.status.code(), Some(1), "{}", stderr(&missing_build));
    assert!(stderr(&missing_build).contains("vela-no-such-cc"), "{}", stderr(&missing_build));

    let missing_run = vela(&["run", "--cc", "vela-no-such-cc", src.to_str().unwrap()]);
    assert_eq!(missing_run.status.code(), Some(1), "{}", stderr(&missing_run));
    assert!(stderr(&missing_run).contains("vela-no-such-cc"), "{}", stderr(&missing_run));

    // A valid `--cc` command with flags succeeds for both build and run.
    let ok_build = vela(&[src.to_str().unwrap(), "-o", exe.to_str().unwrap(), "--cc", "cc -O1"]);
    assert!(ok_build.status.success(), "{}", stderr(&ok_build));
    let ok_run = vela(&["run", "--cc", "cc -O1", "--release", src.to_str().unwrap()]);
    assert!(ok_run.status.success(), "{}", stderr(&ok_run));
    assert_eq!(String::from_utf8_lossy(&ok_run.stdout), "ok\n");

    let _ = std::fs::remove_dir_all(&dir);
}
