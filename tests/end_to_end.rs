//! End-to-end tests of `deslop-please` on small workspaces across Rust,
//! TypeScript/JavaScript, Go, and Python.
//!
//! A fixture family is a base workspace in `tests/fixtures/<family>` and its
//! variants in `tests/variants/<family>/<variant>`, each holding only the files
//! it changes: restructurings that must report the same keys, and a fix.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const TOOL: &str = "deslop-please";
const PROGRAM: &str = env!("CARGO_BIN_EXE_deslop-please");

/// A copy of `fixture`, with `variant`'s files over it, to run `test` in.
fn workspace(fixture: &str, variant: Option<&str>, test: &str) -> PathBuf {
    let copy = Path::new(env!("CARGO_TARGET_TMPDIR")).join(test);
    if copy.exists() {
        std::fs::remove_dir_all(&copy).unwrap();
    }
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    copy_directory(&tests.join("fixtures").join(fixture), &copy);
    if let Some(variant) = variant {
        copy_directory(&tests.join("variants").join(fixture).join(variant), &copy);
    }
    copy
}

fn copy_directory(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_directory(&path, &target);
        } else {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

struct Run {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn run(workspace: &Path, arguments: &[&str]) -> Run {
    run_with(workspace, &[], arguments)
}

/// A run with `variables` set in its environment, and the test's own.
fn run_with(workspace: &Path, variables: &[(&str, &str)], arguments: &[&str]) -> Run {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(PROGRAM)
        .args(arguments)
        .current_dir(workspace)
        // CI sets CARGO_TERM_COLOR=always; the tests read plain text.
        .env("CARGO_TERM_COLOR", "never")
        .envs(variables.iter().copied())
        .output()
        .unwrap();
    let run = Run {
        code: status.code(),
        stdout: String::from_utf8(stdout).unwrap(),
        stderr: String::from_utf8(stderr).unwrap(),
    };
    let variables: Vec<String> = variables
        .iter()
        .map(|(name, value)| format!("{name}='{value}' "))
        .collect();
    eprintln!(
        "$ {}{TOOL} {}\n{}{}",
        variables.concat(),
        arguments.join(" "),
        run.stdout,
        run.stderr
    );
    run
}

/// A run with nothing on `PATH`: analysis must not spawn a subprocess.
fn run_without_path(workspace: &Path, arguments: &[&str]) -> Run {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(PROGRAM)
        .args(arguments)
        .current_dir(workspace)
        .env_clear()
        .env("PATH", "")
        .output()
        .unwrap();
    Run {
        code: status.code(),
        stdout: String::from_utf8(stdout).unwrap(),
        stderr: String::from_utf8(stderr).unwrap(),
    }
}

/// `lint key` for every diagnostic in `workspace`, as the allow file lists them.
fn keys(workspace: &Path) -> Vec<String> {
    configured_keys(workspace, &[])
}

/// The keys of the configuration that `flags` choose.
fn configured_keys(workspace: &Path, flags: &[&str]) -> Vec<String> {
    let allow = workspace.with_extension("keys");
    let mut arguments = vec!["--update-allow", allow.to_str().unwrap()];
    arguments.extend(flags);
    let update = run(workspace, &arguments);
    assert_eq!(update.code, Some(0));
    let mut keys: Vec<String> = std::fs::read_to_string(&allow)
        .unwrap()
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_owned)
        .collect();
    keys.sort();
    keys
}

/// The keys of `family`'s base, or of one of its variants.
fn variant_keys(family: &str, variant: Option<&str>) -> Vec<String> {
    let test = format!("{family}-{}", variant.unwrap_or("base"));
    keys(&workspace(family, variant, &test))
}

#[test]
fn runs_without_any_external_toolchain_on_path() {
    let workspace = workspace("field_leak", None, "no-tools");
    let result = run_without_path(&workspace, &[]);
    assert_eq!(result.code, Some(1));
    assert!(
        result
            .stdout
            .contains("error[field-leak]: `RunQueue::items` is known outside `RunQueue`")
    );
    assert!(result.stderr.is_empty(), "{}", result.stderr);
}

#[test]
fn clean_workspace_exits_zero() {
    let workspace = workspace("clean", None, "clean");
    let result = run(&workspace, &[]);
    assert_eq!(result.code, Some(0));
    assert!(result.stdout.contains(&format!("{TOOL}: ok")));
}

#[test]
fn version_flag_prints_version() {
    let workspace = workspace("clean", None, "version");
    for flag in ["--version", "-V", "version"] {
        let result = run(&workspace, &[flag]);
        assert_eq!(result.code, Some(0), "{flag}");
        assert_eq!(
            result.stdout.trim(),
            format!("{TOOL} {}", env!("CARGO_PKG_VERSION")),
            "{flag}"
        );
        assert!(result.stderr.is_empty(), "{flag}");
    }
}

#[test]
fn json_output_reports_diagnostics() {
    let clean_workspace = workspace("clean", None, "json-clean");
    let result = run(&clean_workspace, &["--json"]);
    assert_eq!(result.code, Some(0));
    let value: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    assert_eq!(value["ok"], true);
    assert_eq!(value["count"], 0);
    assert_eq!(value["fixed_allowed"], 0);
    assert_eq!(value["diagnostics"], serde_json::json!([]));

    let leak_workspace = workspace("field_leak", None, "json-field-leak");
    let result = run(&leak_workspace, &["--json"]);
    assert_eq!(result.code, Some(1));
    let value: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    assert_eq!(value["ok"], false);
    assert_eq!(value["count"], 2);
    let diagnostics = value["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 2);
    assert!(
        diagnostics
            .iter()
            .all(|d| d["lint"] == "field-leak" && d["file"].is_string() && d["line"].is_number())
    );
}

#[test]
fn sarif_output_reports_diagnostics() {
    let clean_workspace = workspace("clean", None, "sarif-clean");
    let result = run(&clean_workspace, &["--sarif"]);
    assert_eq!(result.code, Some(0));
    let value: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    assert_eq!(value["version"], "2.1.0");
    assert_eq!(
        value["$schema"],
        "https://json.schemastore.org/sarif-2.1.0.json"
    );
    let run_obj = &value["runs"][0];
    assert_eq!(run_obj["tool"]["driver"]["name"], TOOL);
    assert_eq!(
        run_obj["tool"]["driver"]["rules"].as_array().unwrap().len(),
        8
    );

    let rules = run_obj["tool"]["driver"]["rules"].as_array().unwrap();
    for id in [
        "module-cycle",
        "tangle",
        "field-leak",
        "shallow-module",
        "wide-directory",
        "long-file",
    ] {
        assert!(rules.iter().any(|rule| rule["id"] == id));
    }
    assert_eq!(run_obj["results"], serde_json::json!([]));

    let leak_workspace = workspace("field_leak", None, "sarif-field-leak");
    let result = run(&leak_workspace, &["--sarif"]);
    assert_eq!(result.code, Some(1));
    let value: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let results = value["runs"][0]["results"].as_array().unwrap();
    assert_eq!(results.len(), 2);
    assert!(results.iter().all(|r| {
        r["ruleId"] == "field-leak"
            && r["level"] == "error"
            && r["partialFingerprints"]["deslop-please/v1"].is_string()
            && r["locations"][0]["physicalLocation"]["artifactLocation"]["uri"].is_string()
            && r["locations"][0]["physicalLocation"]["region"]["startLine"].is_number()
    }));

    let cycle_workspace = workspace("module_cycle", None, "sarif-module-cycle");
    let result = run(&cycle_workspace, &["--sarif"]);
    assert_eq!(result.code, Some(1));
    let value: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let results = value["runs"][0]["results"].as_array().unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0]["ruleId"], "module-cycle");
    assert_eq!(results[0]["relatedLocations"].as_array().unwrap().len(), 2);
}

#[test]
fn a_leaked_field_leaks_however_it_is_reached_and_not_once_the_type_does_the_work() {
    let run_queue = run(&workspace("field_leak", None, "field_leak"), &[]);
    assert_eq!(run_queue.code, Some(1));
    assert!(run_queue.stdout.contains(
        "error[field-leak]: `RunQueue::items` is known outside `RunQueue`: 4 places in 2 modules"
    ));
    // `backlog` and `drained` only read `head`.
    assert!(run_queue.stdout.contains(
        "    runqueue::queue::ring::RunQueue\n\
         \x20     items ◀━┳━ 2  runqueue::sched::policy\n\
         \x20             ┗━ 2  runqueue::sched::report\n\
         \x20     also known outside: head\n\
         \x20     kept: limit\n"
    ));
    let leaked = [
        "field-leak runqueue::queue::ring::RunQueue::head",
        "field-leak runqueue::queue::ring::RunQueue::items",
    ];
    for variant in ["getters", "let_getters", "pasted", "tuple_getter"] {
        assert_eq!(
            variant_keys("field_leak", Some(variant)),
            leaked,
            "{variant}"
        );
    }
    // `all_pub` has no private field that syntax-only analysis can prove is
    // kept (preventing false positives on all-`pub` DTOs); the rest either move
    // work into the type, forward through a field, or only read a value.
    for variant in ["all_pub", "real", "passed_on", "read", "lent_read"] {
        assert_eq!(
            variant_keys("field_leak", Some(variant))
                .into_iter()
                .filter(|key| key.starts_with("field-leak "))
                .collect::<Vec<_>>(),
            Vec::<String>::new(),
            "{variant}"
        );
    }
}

#[test]
fn lending_getter_bound_to_a_local_and_field_forwarding_to_getter_still_leak() {
    let workspace = workspace("field_leak", Some("getters"), "let-bind-getter");
    let ring = workspace.join("src/queue/ring.rs");
    std::fs::write(
        &ring,
        "pub struct Task(pub u32);\n\
         pub struct RunQueue {\n\
             items: Vec<Task>,\n\
             bytes: Vec<u8>,\n\
             tag: &'static str,\n\
             limit: usize,\n\
         }\n\
         impl RunQueue {\n\
             pub fn new(limit: usize) -> Self {\n\
                 Self { items: Vec::new(), bytes: Vec::new(), tag: \"\", limit }\n\
             }\n\
             pub fn full(&self) -> bool { self.items.len() >= self.limit }\n\
             pub fn items(&self) -> &Vec<Task> { &self.items }\n\
             pub fn bytes(&self) -> &[u8] { &self.bytes }\n\
             pub fn tag(&self) -> &str { self.tag }\n\
         }\n",
    )
    .unwrap();
    let policy = workspace.join("src/sched/policy.rs");
    std::fs::write(
        &policy,
        "use crate::queue::RunQueue;\n\
         pub fn peek(queue: &RunQueue) {\n\
             let _items = queue.items();\n\
             let _bytes = queue.bytes();\n\
             let _tag = queue.tag();\n\
         }\n",
    )
    .unwrap();
    let report = workspace.join("src/sched/report.rs");
    std::fs::write(
        &report,
        "use crate::queue::RunQueue;\npub fn ok(_: &RunQueue) {}\n",
    )
    .unwrap();
    // `&Vec<Task>` leaks; plain-data `&[u8]` (on `Vec<u8>`) and `Copy` `&str` field do not.
    assert_eq!(
        keys(&workspace),
        ["field-leak runqueue::queue::ring::RunQueue::items"]
    );

    // A forwarder delegating `self.inner.items()` to an accessor still leaks `inner`'s field,
    // and `Self::new()` return-type resolution catches leaks through `let q = Self::new(...)`.
    std::fs::write(
        &ring,
        "pub struct Task(pub u32);\n\
         pub struct Inner { pub(crate) items: Vec<Task>, limit: usize }\n\
         impl Inner {\n\
             pub fn new(limit: usize) -> Self { Self { items: Vec::new(), limit } }\n\
             pub fn full(&self) -> bool { self.items.len() >= self.limit }\n\
             pub fn items(&self) -> &Vec<Task> { &self.items }\n\
         }\n\
         pub struct RunQueue { inner: Inner, tag: usize }\n\
         impl RunQueue {\n\
             pub fn new(limit: usize) -> Self { Self { inner: Inner::new(limit), tag: 0 } }\n\
             pub fn full(&self) -> bool { self.tag == 0 && self.inner.full() }\n\
             pub fn items(&self) -> &Vec<Task> { self.inner.items() }\n\
         }\n",
    )
    .unwrap();
    assert_eq!(
        keys(&workspace),
        ["field-leak runqueue::queue::ring::Inner::items"]
    );
}

#[test]
fn a_module_cycle_stays_one_through_a_re_export_or_a_relay_until_code_moves_where_it_is_used() {
    let net = run(&workspace("module_cycle", None, "module_cycle"), &[]);
    assert_eq!(net.code, Some(1));
    assert!(
        net.stdout
            .contains("error[module-cycle]: 2 modules in `net` use each other in a circle")
    );
    assert!(!net.stdout.contains("error[tangle]"));
    // Things in a chain: moving `BACKLOG_MOST` to its one user breaks it.
    assert!(net.stdout.contains(
        "    ┌─▶ kinds\n\
         \x20   │     ┃ kinds.rs:10  Stream::new uses BACKLOG_MOST\n\
         \x20   │     ▼\n\
         \x20   │   socket\n\
         \x20   │     │ socket.rs:5  listen uses Stream::{self, new}\n\
         \x20   └─────┘\n"
    ));
    assert_eq!(
        variant_keys("module_cycle", Some("reexported")),
        ["module-cycle net::kinds,net::socket"]
    );
    assert_eq!(
        variant_keys("module_cycle", Some("relayed")),
        ["module-cycle net::kinds,net::limits,net::socket"]
    );
    assert_eq!(
        variant_keys("module_cycle", Some("moved")),
        Vec::<String>::new()
    );
}

#[test]
fn a_module_built_only_for_tests_is_test_code_whatever_its_name() {
    // `kinds` declares `#[cfg(test)] mod harness;`, whose `fixtures` call
    // `socket`, and `#[cfg(all(test, not(miri)))] mod probe { .. }`, which
    // does too. Test code makes no circle with `socket`.
    let workspace = workspace("module_cycle", Some("for_tests"), "module_cycle-for_tests");
    assert_eq!(keys(&workspace), Vec::<String>::new());
    // Built for more than the tests, `harness` is code of `kinds` that uses `socket`.
    let kinds = workspace.join("src/kinds.rs");
    let text = std::fs::read_to_string(&kinds).unwrap();
    std::fs::write(
        &kinds,
        text.replace("#[cfg(test)]", "#[cfg(any(test, miri))]"),
    )
    .unwrap();
    assert_eq!(
        keys(&workspace),
        ["module-cycle net::kinds,net::socket"],
        "#[cfg(any(test, miri))]"
    );

    // Removing `#[cfg(all(test, not(miri)))]` leaves `#[test]` on `listens`, which
    // is still a test function; removing `#[test]` too turns it into production code.
    let uncfg = text.replace("#[cfg(all(test, not(miri)))]", "");
    std::fs::write(&kinds, &uncfg).unwrap();
    assert_eq!(keys(&workspace), Vec::<String>::new());
    std::fs::write(&kinds, uncfg.replace("#[test]", "")).unwrap();
    assert_eq!(
        keys(&workspace),
        ["module-cycle net::kinds,net::socket"],
        "unattributed probe::listens"
    );

    // An example builds a module at the same path for itself: the module is
    // not test code, the library's code in it included.
    std::fs::write(&kinds, &text).unwrap();
    let demo = workspace.join("examples/demo");
    std::fs::create_dir_all(demo.join("kinds")).unwrap();
    std::fs::write(
        demo.join("main.rs"),
        "mod kinds;\nfn main() {\n    kinds::harness::run();\n}\n",
    )
    .unwrap();
    std::fs::write(demo.join("kinds.rs"), "pub mod harness;\n").unwrap();
    std::fs::write(demo.join("kinds/harness.rs"), "pub fn run() {}\n").unwrap();
    assert_eq!(keys(&workspace), ["module-cycle net::kinds,net::socket"]);
}

#[test]
fn a_tangle_stays_one_however_it_is_laid_out_until_it_is_one_module_or_untied() {
    let tasks_and_timers = "tangle boot::kernel::tasks::Tasks,boot::kernel::timers::Timers";
    let cycle = "module-cycle boot::kernel::tasks,boot::kernel::timers";
    let boot = run(&workspace("tangle", None, "tangle"), &[]);
    assert!(
        boot.stdout
            .contains("error[tangle]: 2 things know each other in a circle, across 2 modules")
    );
    assert!(boot.stdout.contains(
        "    ┌─▶ boot::kernel::tasks::Tasks\n\
         \x20   │     ┃ tasks.rs:17   Tasks::spawn uses Timers::{self, arm}\n\
         \x20   │     ▼\n\
         \x20   │   boot::kernel::timers::Timers\n\
         \x20   │     │ timers.rs:16  Timers::fire uses Tasks::{self, wake}\n\
         \x20   └─────┘\n"
    ));
    assert!(
        boot.stdout.contains(
            "error[module-cycle]: 2 modules in `boot::kernel` use each other in a circle"
        )
    );
    // Moving an `impl` block or lifting a type into the parent's file puts the
    // modules in order, and leaves the tangle.
    assert_eq!(
        variant_keys("tangle", Some("impl_moved")),
        [tasks_and_timers]
    );
    assert_eq!(
        variant_keys("tangle", Some("lifted")),
        ["tangle boot::kernel::Tasks,boot::kernel::timers::Timers"]
    );
    // The figure's fix: `Tasks` stays lifted, and `tick` unties it from `Timers`.
    for variant in ["merged", "real", "lifted_untied"] {
        assert_eq!(
            variant_keys("tangle", Some(variant)),
            Vec::<String>::new(),
            "{variant}"
        );
    }

    let ring = workspace("tangle", Some("ring"), "tangle-ring");
    let result = run(&ring, &[]);
    assert!(
        result
            .stdout
            .contains("error[tangle]: 8 things know each other in a circle, all in `boot::ring`")
    );
    let ring_key = "tangle boot::ring::A,boot::ring::B,boot::ring::C,boot::ring::D,\
                    boot::ring::E,boot::ring::F,boot::ring::G,boot::ring::H";
    assert_eq!(keys(&ring), [cycle, tasks_and_timers, ring_key]);
}

#[test]
fn a_shallow_module_stays_shallow_however_it_is_dressed_until_it_does_more_with_less() {
    let store = run(&workspace("shallow", None, "shallow"), &[]);
    assert!(store.stdout.contains(
        "error[shallow-module]: `inventory::store` is shallow: it shows 9 of its 15 functions"
    ));
    assert!(store.stdout.contains(
        "= note: `Store` shows 9 functions: Store::contains, Store::get, Store::insert, \
         Store::is_full, Store::largest, Store::new, Store::remove, +2 more"
    ));
    assert!(store.stdout.contains(
        "                  7\n\
         \x20   shows  ███████│██ 9\n\
         \x20   hides  ██████ │ 6\n\
         \x20   Store  ███████│██ 9\n"
    ));
    let shallow = ["shallow-module inventory::store"];
    // Some or all of its methods made free functions that use the store:
    // they are still the store's functions.
    for variant in [
        "padded",
        "impls_moved",
        "pub_field",
        "private_modules",
        "some_free_functions",
        "free_functions",
    ] {
        assert_eq!(variant_keys("shallow", Some(variant)), shallow, "{variant}");
    }
    // `is_full` names the store only in its signature.
    let free = run(
        &workspace("shallow", Some("free_functions"), "shallow-free"),
        &[],
    );
    assert!(free.stdout.contains(
        "= note: `Store` shows 9 functions: Store::new, contains, get, insert, is_full, \
         largest, remove, +2 more"
    ));
    assert_eq!(variant_keys("shallow", Some("deep")), Vec::<String>::new());
}

#[test]
fn small_types_that_each_show_a_few_functions_are_not_shallow_however_many_they_show_in_all() {
    let stats = run(&workspace("small_types", None, "small_types"), &[]);
    assert!(stats.stdout.contains(&format!("{TOOL}: ok")));
    assert_eq!(stats.code, Some(0));
}

#[test]
fn a_long_file_and_a_wide_directory_are_reported_until_they_are_split() {
    let workspace = workspace("clean", None, "layout");
    let kinds = workspace.join("src/kinds.rs");
    let original = std::fs::read_to_string(&kinds).unwrap();
    let padded = original.clone() + &"\n".repeat(2_000 - original.lines().count());
    std::fs::write(&kinds, &padded).unwrap();
    let socket = workspace.join("src/socket");
    let mod_rs = socket.join("mod.rs");
    let socket_mod = std::fs::read_to_string(&mod_rs).unwrap();
    let parts = |count: usize| {
        let declared: String = (1..=count).map(|n| format!("mod part{n};\n")).collect();
        std::fs::write(&mod_rs, declared + &socket_mod).unwrap();
        for n in 1..=count {
            let part = format!("pub struct Part{n};\n");
            std::fs::write(socket.join(format!("part{n}.rs")), part).unwrap();
        }
    };
    // 2,000 lines, and 15 files: at the most, not past it.
    parts(13);
    assert_eq!(keys(&workspace), Vec::<String>::new());

    parts(14);
    std::fs::write(&kinds, padded + "pub struct Late;\n").unwrap();
    let result = run(&workspace, &[]);
    assert_eq!(result.code, Some(1));
    assert!(result.stdout.contains(
        "error[wide-directory]: `src/socket/` is wide: it holds 16 files and directories, \
         more than 15\n\
         \x20 --> src/socket/mod.rs:1:1\n\
         \x20 = note: 16 files: datagram.rs, mod.rs, part1.rs, part10.rs, part11.rs, \
         part12.rs, part13.rs, +9 more\n\
         \x20                        15\n\
         \x20   holds  ███████████████│█ 16\n"
    ));
    assert!(result.stdout.contains(
        "error[long-file]: `src/kinds.rs` is long: it has 2001 lines, more than 2000\n\
         \x20 --> src/kinds.rs:1:1\n"
    ));
    assert_eq!(
        keys(&workspace),
        ["long-file src/kinds.rs", "wide-directory src/socket/"]
    );
}

#[test]
fn the_allow_file_suppresses_only_existing_entries_and_notes_what_is_fixed() {
    let workspace = workspace("field_leak", None, "allow");
    let allow = workspace.with_extension("allow");
    let allow = allow.to_str().unwrap();
    assert_eq!(run(&workspace, &["--update-allow", allow]).code, Some(0));
    let allowed = run(&workspace, &["--allow", allow]);
    assert_eq!(allowed.code, Some(0));
    assert!(allowed.stdout.contains(&format!("{TOOL}: ok")));

    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/variants/field_leak/real");
    copy_directory(&real, &workspace);
    let fixed = run(&workspace, &["--allow", allow]);
    assert_eq!(fixed.code, Some(0));
    assert!(fixed.stdout.contains("2 allowed entries"));
    assert!(fixed.stdout.contains("now fixed"));

    let lib = workspace.join("src/lib.rs");
    let ring = "\npub mod ring {\n    pub struct A(pub Option<Box<B>>);\n    pub struct B(pub Option<Box<C>>);\n\
                pub struct C(pub Option<Box<D>>);\n    pub struct D(pub Option<Box<E>>);\n\
                pub struct E(pub Option<Box<F>>);\n    pub struct F(pub Option<Box<G>>);\n\
                pub struct G(pub Option<Box<H>>);\n    pub struct H(pub Option<Box<A>>);\n}\n";
    let with_ring = std::fs::read_to_string(&lib).unwrap() + ring;
    std::fs::write(&lib, with_ring).unwrap();
    let new = run(&workspace, &["--allow", allow]);
    assert_eq!(new.code, Some(1));
    assert!(new.stdout.contains("error[tangle]: 8 things"));
    assert!(!new.stdout.contains("field-leak"));
}

#[test]
fn across_crates_a_field_leaks_and_test_code_is_left_out() {
    let workspace = workspace("two_crates", None, "two_crates");
    assert_eq!(run(&workspace, &[]).code, Some(0));

    let lib = workspace.join("crates/lib/src/lib.rs");
    let vault = "\npub struct Plain { pub x: u32, pub y: u32 }\n\
                 pub struct Vault { secret: u32, pub leaked: u32 }\n\
                 impl Vault {\n    pub fn new() -> Self { Self { secret: 1, leaked: 2 } }\n    \
                 pub fn next(&self) -> u32 { self.secret + 1 }\n}\n\
                 #[cfg(test)]\nmod tests {\n    #[test]\n    fn peeks() { let _ = super::Vault::new().leaked; }\n}\n";
    std::fs::write(&lib, std::fs::read_to_string(&lib).unwrap() + vault).unwrap();
    let it = workspace.join("app/tests/it.rs");
    let peeks = "\n#[test]\nfn peeks() {\n    let _ = lib::Vault::new().leaked;\n}\n";
    std::fs::write(&it, std::fs::read_to_string(&it).unwrap() + peeks).unwrap();

    let main = workspace.join("app/src/main.rs");
    let original = std::fs::read_to_string(&main).unwrap();
    let plain = format!("{original}\nfn bump_plain(p: &mut lib::Plain) {{ p.x += 1; }}\n");
    std::fs::write(&main, plain).unwrap();
    assert_eq!(keys(&workspace), Vec::<String>::new());
    let read = format!("{original}\nfn read_vault(v: &lib::Vault) -> u32 {{ v.leaked }}\n");
    std::fs::write(&main, read).unwrap();
    assert_eq!(keys(&workspace), Vec::<String>::new());

    let leak = format!("{original}\nfn bump_vault(v: &mut lib::Vault) {{ v.leaked += 1; }}\n");
    std::fs::write(&main, leak).unwrap();
    let result = run(&workspace, &[]);
    assert_eq!(result.code, Some(1));
    assert!(result.stdout.contains(
        "error[field-leak]: `Vault::leaked` is known outside `Vault`: 1 place in 1 module"
    ));
    assert_eq!(keys(&workspace), ["field-leak lib::Vault::leaked"]);
}

#[test]
fn integration_test_submodules_named_after_a_library_module_do_not_make_it_shallow() {
    let workspace = workspace("clean", None, "test_target_same_name");
    let lib = workspace.join("src/lib.rs");
    std::fs::write(
        &lib,
        "pub mod queue;\npub fn run() -> u32 {\n    \
         queue::f1() + queue::f2() + queue::f3() + queue::f4() \
         + queue::f5() + queue::f6() + queue::f7() + queue::f8()\n}\n",
    )
    .unwrap();
    std::fs::write(
        workspace.join("src/queue.rs"),
        "pub fn f1() -> u32 { 1 }\npub fn f2() -> u32 { 2 }\n\
         pub fn f3() -> u32 { 3 }\npub fn f4() -> u32 { 4 }\n\
         pub fn f5() -> u32 { 5 }\npub fn f6() -> u32 { 6 }\n\
         pub fn f7() -> u32 { 7 }\npub fn f8() -> u32 { 8 }\n",
    )
    .unwrap();
    // Leaf module `src/queue.rs` is not judged by `shallow-module`.
    assert_eq!(keys(&workspace), Vec::<String>::new());

    // An integration test target declaring `mod queue;` with child module `part`
    // and an inline `mod helper` must not turn `src/queue.rs` into a parent
    // module judged by `shallow-module`, while layout checks still see test files.
    std::fs::create_dir_all(workspace.join("tests/queue")).unwrap();
    std::fs::write(workspace.join("tests/main.rs"), "mod queue;\n").unwrap();
    std::fs::write(
        workspace.join("tests/queue/mod.rs"),
        "mod part;\nmod helper {\n    pub fn expected() -> u32 { 36 }\n}\n",
    )
    .unwrap();
    std::fs::write(
        workspace.join("tests/queue/part.rs"),
        "#[test]\nfn runs() { assert_eq!(clean::run(), super::helper::expected()); }\n",
    )
    .unwrap();
    assert_eq!(keys(&workspace), Vec::<String>::new());

    // Layout checks still apply to files inside `tests/queue/`.
    let long = "#[test]\nfn runs() { assert_eq!(clean::run(), super::helper::expected()); }\n"
        .to_owned()
        + &"\n".repeat(2000);
    std::fs::write(workspace.join("tests/queue/part.rs"), long).unwrap();
    assert_eq!(keys(&workspace), ["long-file tests/queue/part.rs"]);
}

#[test]
fn a_binary_that_includes_another_binarys_root_changes_nothing_however_the_two_sort() {
    // `git-wt` sorts before `wt`, and `include!`s its root, `src/main.rs`.
    let wt = run(&workspace("included_root", None, "included_root"), &[]);
    assert_eq!(wt.code, Some(1));
    assert!(wt.stdout.contains(
        "error[field-leak]: `Args::verbose` is known outside `Args`: 1 place in 1 module\n\
         \x20 --> src/main.rs:5:1\n"
    ));
    let leaked = ["field-leak wt::cli::Args::verbose"];
    assert_eq!(variant_keys("included_root", None), leaked);
    assert_eq!(variant_keys("included_root", Some("renamed")), leaked);
}

#[test]
fn a_file_included_inside_a_module_is_that_module() {
    let flags = run(&workspace("included_module", None, "included_module"), &[]);
    assert_eq!(flags.code, Some(1));
    assert!(flags.stdout.contains(
        "error[field-leak]: `Flags::names` is known outside `Flags`: 1 place in 1 module\n\
         \x20 --> build.rs:6:1\n"
    ));
    assert!(flags.stdout.contains("kept: target"));
    assert_eq!(
        variant_keys("included_module", None),
        ["field-leak flags::flags::Flags::names"]
    );
}

#[test]
fn a_target_features_or_rustflags_bring_in_the_code_behind_their_cfg() {
    let workspace = workspace("gated", None, "gated");
    let console = "module-cycle gated::console::handle,gated::console::modes";
    let export = "module-cycle gated::export::csv,gated::export::rows";
    let metrics = "module-cycle gated::metrics::counter,gated::metrics::sink";
    let host_has_console = cfg!(any(windows, target_arch = "aarch64"));
    let mut host_default = vec![metrics];
    let mut with_export = vec![export, metrics];
    let mut all_features = vec![export, metrics];
    let mut no_default_features = Vec::new();
    let mut export_only = vec![export];
    if host_has_console {
        host_default.push(console);
        with_export.push(console);
        all_features.push(console);
        no_default_features.push(console);
        export_only.push(console);
    }
    host_default.sort();
    with_export.sort();
    all_features.sort();
    export_only.sort();

    assert_eq!(keys(&workspace), host_default);
    assert_eq!(
        configured_keys(&workspace, &["--target", "x86_64-pc-windows-msvc"]),
        [console, metrics]
    );
    assert_eq!(
        configured_keys(&workspace, &["--features", "export"]),
        with_export
    );
    assert_eq!(
        configured_keys(&workspace, &["--all-features"]),
        all_features
    );
    assert_eq!(
        configured_keys(&workspace, &["--no-default-features"]),
        no_default_features
    );
    assert_eq!(
        configured_keys(&workspace, &["-F", "export", "--no-default-features"]),
        export_only
    );

    let rustflags = run_with(&workspace, &[("RUSTFLAGS", "--cfg rustflags_console")], &[]);
    assert_eq!(rustflags.code, Some(1));
    assert!(rustflags.stdout.contains("2 modules in `gated::console`"));
}

#[test]
fn a_typescript_workspace_reports_its_cycles_tangles_and_leaks() {
    let workspace = workspace("typescript", None, "typescript");
    let result = run(&workspace, &[]);
    assert_eq!(result.code, Some(1));
    // The `clock` and `queue` cycle exists only through both a `tsconfig`
    // path (`@/clock`) and a barrel: `queue/index.ts` re-exports `ring`,
    // `ring` imports `@/clock`, and `clock` imports `./queue`.
    assert!(
        result
            .stdout
            .contains("error[module-cycle]: 2 modules in `web/src` use each other in a circle")
    );
    assert!(
        result
            .stdout
            .contains("error[tangle]: 2 things know each other in a circle, across 2 modules")
    );
    // The two leaks are read through `@/queue/ring`, so they need the alias too.
    assert!(result.stdout.contains(
        "error[field-leak]: `Ring::items` is known outside `Ring`: 2 places in 2 modules"
    ));
    assert!(result.stdout.contains(
        "    web/src/queue/ring/Ring\n\
         \x20     items ◀━┳━ 1  web/src/sched/policy\n\
         \x20             ┗━ 1  web/src/sched/report\n\
         \x20     also known outside: head\n\
         \x20     kept: limit\n"
    ));
    assert_eq!(
        keys(&workspace),
        [
            "field-leak web/src/queue/ring/Ring::head",
            "field-leak web/src/queue/ring/Ring::items",
            "module-cycle web/src/clock,web/src/queue",
            "module-cycle web/src/kernel/tasks,web/src/kernel/timers",
            "tangle web/src/clock/tick,web/src/queue/ring/Ring",
        ]
    );
}

#[test]
fn typescript_array_mutation_untyped_getters_and_default_class_leaks_are_caught() {
    let workspace = workspace("typescript", None, "typescript-regressions");
    // Mutating an array field via `.push()` leaks `items`, and an untyped getter
    // returning an array field leaks `items` too.
    std::fs::write(
        workspace.join("src/queue/ring.ts"),
        "export default class Ring {\n\
           items: number[] = [];\n\
           limit: number = 8;\n\
           full(): boolean { return this.items.length >= this.limit; }\n\
           get itemsRef() { return this.items; }\n\
         }\n",
    )
    .unwrap();
    std::fs::write(
        workspace.join("src/queue/index.ts"),
        "export { default as Ring } from './ring';\n",
    )
    .unwrap();
    std::fs::write(
        workspace.join("src/clock.ts"),
        "export function tick(): number { return 1; }\n",
    )
    .unwrap();
    std::fs::write(
        workspace.join("src/sched/policy.ts"),
        "import Ring from '@/queue/ring';\n\
         export function admit(ring: Ring): void { ring.items.push(1); }\n",
    )
    .unwrap();
    std::fs::write(
        workspace.join("src/sched/report.ts"),
        "import Ring from '@/queue/ring';\n\
         export function peek(ring: Ring): number[] { return ring.itemsRef; }\n",
    )
    .unwrap();
    let result = run(&workspace, &[]);
    assert_eq!(result.code, Some(1));
    assert!(
        result.stdout.contains(
            "error[field-leak]: `Ring::items` is known outside `Ring`: 2 places in 2 modules"
        ),
        "{}",
        result.stdout
    );
}

#[test]
fn a_go_workspace_reports_a_field_leak_and_a_tangle_and_skips_test_files() {
    let workspace = workspace("go", None, "go");
    let result = run(&workspace, &[]);
    assert_eq!(result.code, Some(1));
    assert!(result.stdout.contains(
        "error[field-leak]: `Queue::Items` is known outside `Queue`: 1 place in 1 module"
    ));
    assert!(result.stdout.contains(
        "    example.com/demo/queue/Queue\n\
         \x20     Items ◀━━━ 1  example.com/demo/app\n\
         \x20     kept: limit\n"
    ));
    assert!(result.stdout.contains(
        "error[tangle]: 8 things know each other in a circle, all in `example.com/demo/ring`"
    ));
    // `app_test.go` writes the field too, but test code never counts.
    assert!(!result.stdout.contains("app_test.go"), "{}", result.stdout);
    assert_eq!(
        keys(&workspace),
        [
            "field-leak example.com/demo/queue/Queue::Items",
            "tangle example.com/demo/ring/A,example.com/demo/ring/B,\
             example.com/demo/ring/C,example.com/demo/ring/D,example.com/demo/ring/E,\
             example.com/demo/ring/F,example.com/demo/ring/G,example.com/demo/ring/H",
        ]
    );
}

#[test]
fn a_python_workspace_reports_its_cycle_tangle_property_leak_and_skips_test_files() {
    let workspace = workspace("python", None, "python");
    let result = run(&workspace, &[]);
    assert_eq!(result.code, Some(1));
    assert!(
        result
            .stdout
            .contains("error[module-cycle]: 2 modules in `app` use each other in a circle")
    );
    assert!(
        result
            .stdout
            .contains("error[tangle]: 2 things know each other in a circle, across 2 modules")
    );
    assert!(result.stdout.contains(
        "error[field-leak]: `RunQueue::items` is known outside `RunQueue`: 1 place in 1 module"
    ));
    // The property getter hands the list out: `app/queue/__init__.py` and
    // `app/__init__.py` re-export the class the consumer imports it from.
    assert!(result.stdout.contains(
        "    app.queue.ring.RunQueue\n\
         \x20     items ◀━━━ 1  app.consumer\n\
         \x20     kept: _limit\n"
    ));
    assert!(
        result.stdout.contains("through `contents`"),
        "{}",
        result.stdout
    );
    // `tests/test_queue.py` writes the field too, but test code never counts.
    assert!(
        !result.stdout.contains("test_queue.py"),
        "{}",
        result.stdout
    );
    assert_eq!(
        keys(&workspace),
        [
            "field-leak app.queue.ring.RunQueue::items",
            "module-cycle app.a,app.b",
            "tangle app.a.Alpha,app.b.Beta",
        ]
    );
}

#[test]
fn a_mixed_workspace_reports_every_language_and_lang_chooses_one() {
    let go = "field-leak example.com/mixed/gosvc/Queue::Items";
    let rust = "field-leak core::ring::Ring::items";
    let python = "module-cycle pysvc.a,pysvc.b";
    let typescript = "module-cycle web/src/a,web/src/b";
    let workspace = workspace("mixed", None, "mixed");
    let result = run(&workspace, &[]);
    assert_eq!(result.code, Some(1));
    assert!(
        result
            .stdout
            .contains("error[field-leak]: `Ring::items` is known outside `Ring`")
    );
    assert!(
        result
            .stdout
            .contains("error[field-leak]: `Queue::Items` is known outside `Queue`")
    );
    assert!(
        result
            .stdout
            .contains("error[module-cycle]: 2 modules in `web/src` use each other in a circle")
    );
    assert!(
        result
            .stdout
            .contains("error[module-cycle]: 2 modules in `pysvc` use each other in a circle")
    );
    assert_eq!(keys(&workspace), [rust, go, python, typescript]);
    assert_eq!(configured_keys(&workspace, &["--lang", "rust"]), [rust]);
    assert_eq!(configured_keys(&workspace, &["--lang", "go"]), [go]);
    assert_eq!(configured_keys(&workspace, &["--lang", "python"]), [python]);
    assert_eq!(configured_keys(&workspace, &["--lang", "ts"]), [typescript]);
    assert_eq!(
        configured_keys(&workspace, &["--lang", "javascript"]),
        [typescript]
    );
    assert_eq!(
        configured_keys(&workspace, &["--lang=rs,ts"]),
        [rust, typescript]
    );
    assert_eq!(configured_keys(&workspace, &["--lang=go,py"]), [go, python]);
}

/// Writes `text` at `path` in `workspace`, and the directories it is in.
fn write(workspace: &Path, path: &str, text: &str) {
    let path = workspace.join(path);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn a_test_that_waits_on_or_reads_the_real_clock_is_reported_in_every_language() {
    let workspace = workspace("mixed", None, "time-in-test");
    let before = keys(&workspace);
    // Rust: a test that sleeps and reads the clock. One that yields, two on
    // tokio's paused clock, one calling a `sleep` of its own, a benchmark,
    // and code that is not a test, are not reported.
    write(
        &workspace,
        "rs/tests/waits.rs",
        "use std::thread::{self, sleep};\n\
         use std::time::{Duration, Instant};\n\
         \n\
         #[test]\n\
         fn waits() {\n\
         \x20   let start = Instant::now();\n\
         \x20   thread::sleep(Duration::from_millis(10));\n\
         \x20   sleep(Duration::from_millis(10));\n\
         \x20   assert!(start.elapsed() >= Duration::from_millis(20));\n\
         }\n\
         \n\
         #[test]\n\
         fn yields() {\n\
         \x20   thread::sleep(Duration::ZERO);\n\
         }\n\
         \n\
         #[tokio::test(start_paused = true)]\n\
         async fn starts_paused() {\n\
         \x20   tokio::time::sleep(Duration::from_secs(60)).await;\n\
         }\n\
         \n\
         #[tokio::test]\n\
         async fn pauses() {\n\
         \x20   tokio::time::pause();\n\
         \x20   tokio::time::sleep(Duration::from_secs(60)).await;\n\
         }\n\
         \n\
         mod own {\n\
         \x20   fn sleep() {}\n\
         \n\
         \x20   #[test]\n\
         \x20   fn calls_its_own() {\n\
         \x20       sleep();\n\
         \x20   }\n\
         }\n",
    );
    write(
        &workspace,
        "rs/benches/timing.rs",
        "fn main() {\n    let start = std::time::Instant::now();\n    \
         println!(\"{:?}\", start.elapsed());\n}\n",
    );
    write(
        &workspace,
        "rs/src/lib.rs",
        "mod ring;\nmod use_it;\n\n\
         pub fn stamp() -> std::time::Instant {\n    std::time::Instant::now()\n}\n",
    );
    // Go: a sleep is reported; a timeout in a `select`, a fake clock and a
    // benchmark are not.
    write(
        &workspace,
        "gosvc/queue_test.go",
        "package gosvc\n\n\
         import (\n\t\"testing\"\n\t\"testing/synctest\"\n\t\"time\"\n)\n\n\
         func TestWaits(t *testing.T) {\n\
         \ttime.Sleep(10 * time.Millisecond)\n\
         \tselect {\n\tcase <-time.After(time.Second):\n\tdefault:\n\t}\n\
         }\n\n\
         func TestBubble(t *testing.T) {\n\
         \tsynctest.Test(t, func(t *testing.T) { time.Sleep(time.Hour) })\n\
         }\n\n\
         func BenchmarkPush(b *testing.B) {\n\
         \tstart := time.Now()\n\
         \tb.ReportMetric(float64(time.Since(start)), \"ns\")\n\
         }\n",
    );
    // Python: a read of the clock is reported; a wait of zero and a frozen
    // clock are not.
    write(
        &workspace,
        "pysvc/test_clock.py",
        "import asyncio\nfrom datetime import datetime\n\n\n\
         def test_reads():\n    assert datetime.now().year > 2000\n\n\n\
         async def test_yields():\n    await asyncio.sleep(0)\n",
    );
    write(
        &workspace,
        "pysvc/test_frozen.py",
        "import time\n\nfrom freezegun import freeze_time\n\n\n\
         @freeze_time(\"2020-01-01\")\n\
         def test_frozen():\n    assert time.time() > 0\n",
    );
    // TypeScript: a test written in no function is its file. A timer of
    // zero and fake timers are not reported.
    write(
        &workspace,
        "web/src/clock.test.ts",
        "test(\"waits\", async () => {\n  \
         await new Promise((done) => setTimeout(done, 10));\n  \
         expect(Date.now()).toBeGreaterThan(0);\n});\n",
    );
    write(
        &workspace,
        "web/src/yields.test.ts",
        "test(\"yields\", async () => {\n  \
         await new Promise((done) => setTimeout(done, 0));\n});\n",
    );
    write(
        &workspace,
        "web/src/fake.test.ts",
        "import { vi } from \"vitest\";\n\n\
         beforeEach(() => {\n  vi.useFakeTimers();\n});\n\n\
         test(\"fakes\", () => {\n  setTimeout(() => {}, 1000);\n  \
         vi.advanceTimersByTime(1000);\n});\n",
    );

    let result = run(&workspace, &[]);
    assert_eq!(result.code, Some(1));
    assert!(result.stdout.contains(
        "error[time-in-test]: `core::waits` uses the real clock: `std::thread::sleep`, \
         `std::time::Instant::now`\n\
         \x20 --> rs/tests/waits.rs:6:1\n\
         \x20 = note: rs/tests/waits.rs:6:1: `std::time::Instant::now`\n\
         \x20 = note: rs/tests/waits.rs:7:1: `std::thread::sleep`\n\
         \x20 = note: rs/tests/waits.rs:8:1: `std::thread::sleep`\n\
         \x20   core::waits\n\
         \x20     ┣━▶ 2  std::thread::sleep\n\
         \x20     ┗━▶ 1  std::time::Instant::now\n"
    ));
    let mut expected = before;
    expected.extend(
        [
            "time-in-test core::waits",
            "time-in-test example.com/mixed/gosvc/TestWaits",
            "time-in-test pysvc.test_clock.test_reads",
            "time-in-test web/src/clock.test.ts",
        ]
        .map(String::from),
    );
    assert_eq!(keys(&workspace), expected);
}

#[test]
fn outside_a_workspace_or_with_a_missing_language_reports_error() {
    let empty = std::env::temp_dir().join(format!("{TOOL}-not-a-workspace-{}", std::process::id()));
    std::fs::create_dir_all(&empty).unwrap();
    let outside = run(&empty, &[]);
    std::fs::remove_dir_all(&empty).unwrap();
    assert_eq!(outside.code, Some(2));
    assert!(
        outside
            .stderr
            .contains("no Rust, TypeScript, Go or Python workspace found"),
        "{}",
        outside.stderr
    );

    let typescript = workspace("typescript", None, "typescript-errors");
    let missing = run(&typescript, &["--lang", "rust"]);
    assert_eq!(missing.code, Some(2));
    assert!(
        missing.stderr.contains("no rust workspace found"),
        "{}",
        missing.stderr
    );

    let unknown = run(&typescript, &["--lang", "cobol"]);
    assert_eq!(unknown.code, Some(2));
    assert!(
        unknown.stderr.contains("'cobol' is not a language"),
        "{}",
        unknown.stderr
    );
}

#[test]
fn pass_through_chain_reports_a_stable_scoped_diagnostic() {
    let fixture = "pass_through_chain";
    let base = workspace(fixture, None, "pass-through-chain-base");
    let key = "pass_through_chain::quote";
    let reported = run_without_path(&base, &[fixture, "--json"]);
    assert_eq!(reported.code, Some(1), "{}", reported.stderr);
    let json: serde_json::Value = serde_json::from_str(&reported.stdout).unwrap();
    assert_eq!(json["count"], 1);
    let finding = &json["diagnostics"][0];
    assert_eq!(finding["lint"], "pass-through-chain");
    assert_eq!(finding["key"], key);
    assert_eq!(finding["file"], "src/lib.rs");
    assert_eq!(finding["line"], 3);
    assert!(
        finding["notes"]
            .as_array()
            .unwrap()
            .iter()
            .any(|note| note.as_str().unwrap().contains("src/lib.rs:7:1"))
    );

    let text = run(&base, &[]);
    assert_eq!(text.code, Some(1));
    assert!(text.stdout.contains("pass-through-chain"));

    let sarif = run(&base, &["--sarif"]);
    let json: serde_json::Value = serde_json::from_str(&sarif.stdout).unwrap();
    assert_eq!(
        json["runs"][0]["results"][0]["ruleId"],
        "pass-through-chain"
    );

    let unrelated = workspace(fixture, Some("unrelated"), "pass-through-chain-unrelated");
    assert_eq!(keys(&unrelated), [format!("pass-through-chain {key}")]);

    let fixed = workspace(fixture, Some("fix"), "pass-through-chain-fix");
    assert!(keys(&fixed).is_empty());
}

#[test]
fn boolean_trap_tracks_the_signature_in_scope_and_keeps_the_key_after_unrelated_edits() {
    let base = workspace("boolean_trap", None, "boolean-trap");
    let scope = "boolean_test::nested";
    let key = "boolean_test::nested::configure";
    let report = run_without_path(&base, &["--json", scope]);
    assert_eq!(report.code, Some(1));
    let json: serde_json::Value = serde_json::from_str(&report.stdout).unwrap();
    assert_eq!(json["count"], 1);
    let diagnostic = &json["diagnostics"][0];
    assert_eq!(diagnostic["lint"], "boolean-trap");
    assert_eq!(diagnostic["key"], key);
    assert_eq!(diagnostic["file"], "src/lib.rs");
    assert_eq!(diagnostic["line"], 2);
    assert_eq!(diagnostic["notes"][0], "arity=3");

    let sarif = run(&base, &["--sarif", scope]);
    let json: serde_json::Value = serde_json::from_str(&sarif.stdout).unwrap();
    assert_eq!(json["runs"][0]["results"][0]["ruleId"], "boolean-trap");

    let allow = base.join("allow");
    assert_eq!(
        run(&base, &["--update-allow", allow.to_str().unwrap()]).code,
        Some(0)
    );
    let unrelated = workspace("boolean_trap", Some("unrelated"), "boolean-trap-unrelated");
    let allowed = run(&unrelated, &["--json", "--allow", allow.to_str().unwrap()]);
    assert_eq!(allowed.code, Some(0));
    let json: serde_json::Value = serde_json::from_str(&allowed.stdout).unwrap();
    assert_eq!(json["fixed_allowed"], 0);

    let fixed = workspace("boolean_trap", Some("fixed"), "boolean-trap-fixed");
    let fixed = run(&fixed, &["--json", "--allow", allow.to_str().unwrap()]);
    assert_eq!(fixed.code, Some(0));
    let json: serde_json::Value = serde_json::from_str(&fixed.stdout).unwrap();
    assert_eq!(json["fixed_allowed"], 1);
}

/// The boolean-trap diagnostics of a `--json` run in `workspace`.
fn boolean_traps(workspace: &Path, arguments: &[&str]) -> (Option<i32>, Vec<serde_json::Value>) {
    let mut arguments = arguments.to_vec();
    arguments.push("--json");
    let report = run_without_path(workspace, &arguments);
    let json: serde_json::Value = serde_json::from_str(&report.stdout).unwrap();
    let diagnostics = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|diagnostic| diagnostic["lint"] == "boolean-trap")
        .cloned()
        .collect();
    (report.code, diagnostics)
}

#[test]
fn a_new_boolean_trap_with_the_name_of_an_allowed_one_still_fails() {
    let cases = [
        ("boolean_trap_keys", "trait_default"),
        ("boolean_trap_typescript", "second_object"),
    ];
    let mut outcomes = Vec::new();
    for (family, variant) in cases {
        let base = workspace(family, None, &format!("{family}-allowed"));
        let allow = base.join("allow");
        assert_eq!(
            run(&base, &["--update-allow", allow.to_str().unwrap()]).code,
            Some(0)
        );
        let added = workspace(family, Some(variant), &format!("{family}-{variant}"));
        let (code, diagnostics) = boolean_traps(&added, &["--allow", allow.to_str().unwrap()]);
        outcomes.push((family, variant, code, diagnostics.len()));
    }
    // Each variant adds one signature whose name an allowed one already has.
    let expected: Vec<_> = cases
        .iter()
        .map(|&(family, variant)| (family, variant, Some(1), 1))
        .collect();
    assert_eq!(
        outcomes, expected,
        "an added signature is hidden by an allowed key"
    );
}

#[test]
fn boolean_trap_keys_name_the_enclosing_class_or_object() {
    let base = workspace(
        "boolean_trap_typescript",
        None,
        "boolean-trap-typescript-keys",
    );
    let (code, diagnostics) = boolean_traps(&base, &[]);
    assert_eq!(code, Some(1));
    let mut keys: Vec<&str> = diagnostics
        .iter()
        .map(|diagnostic| diagnostic["key"].as_str().unwrap())
        .collect();
    let lines: Vec<u64> = diagnostics
        .iter()
        .map(|diagnostic| diagnostic["line"].as_u64().unwrap())
        .collect();
    assert!(lines.contains(&1) && lines.contains(&6) && lines.contains(&12));
    keys.sort();
    let all = keys.len();
    keys.dedup();
    assert_eq!(
        keys.len(),
        all,
        "the free function and the methods share a key"
    );
}

#[test]
fn a_typescript_class_field_arrow_function_with_three_flags_is_reported() {
    let base = workspace(
        "boolean_trap_typescript",
        None,
        "boolean-trap-typescript-field",
    );
    let (_, diagnostics) = boolean_traps(&base, &[]);
    let fields: Vec<&serde_json::Value> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic["line"] == 18 || diagnostic["line"] == 19)
        .collect();
    assert_eq!(fields.len(), 1, "{diagnostics:?}");
    assert_eq!(fields[0]["line"], 18);
    assert_eq!(fields[0]["file"], "src/flags.ts");
    assert_eq!(fields[0]["notes"][0], "arity=3");
}

#[test]
fn a_trait_method_with_three_flags_is_reported_once_at_its_declaration() {
    let base = workspace("boolean_trap_traits", None, "boolean-trap-traits");
    let (code, diagnostics) = boolean_traps(&base, &[]);
    assert_eq!(code, Some(1));
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic["key"], "boolean_traits::Policy::decide");
    assert_eq!(diagnostic["file"], "src/lib.rs");
    assert_eq!(diagnostic["line"], 2);
    assert_eq!(diagnostic["notes"][0], "arity=3");
}

#[test]
fn a_comment_in_a_python_parameter_list_does_not_count_self() {
    let base = workspace("boolean_trap_python", None, "boolean-trap-python");
    let (code, diagnostics) = boolean_traps(&base, &[]);
    assert_eq!(code, Some(1));
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic["key"], "app.report::Report::eight");
    assert_eq!(diagnostic["file"], "app/report.py");
    assert_eq!(diagnostic["line"], 7);
    assert_eq!(diagnostic["notes"][0], "arity=8");
}

#[test]
fn clock_and_pass_through_chain_coexist_in_cli_and_sarif() {
    let workspace = workspace("pass_through_chain", None, "clock-and-chain");
    write(
        &workspace,
        "tests/clock.rs",
        "#[test]\nfn waits() { std::thread::sleep(std::time::Duration::from_millis(1)); }\n",
    );
    let help = run(&workspace, &["--help"]);
    for lint in ["time-in-test", "pass-through-chain"] {
        assert!(help.stdout.contains(lint));
    }

    let result = run(&workspace, &["--sarif"]);
    assert_eq!(result.code, Some(1), "{}", result.stderr);
    let json: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let rules = json["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();
    let results = json["runs"][0]["results"].as_array().unwrap();
    for lint in ["time-in-test", "pass-through-chain"] {
        assert!(rules.iter().any(|rule| rule["id"] == lint));
        assert!(results.iter().any(|result| result["ruleId"] == lint));
    }

    let allow = workspace.join("both.allow");
    let allow = allow.to_str().unwrap();
    assert_eq!(run(&workspace, &["--update-allow", allow]).code, Some(0));
    assert_eq!(run(&workspace, &["--allow", allow]).code, Some(0));
}

/// The keys `lint` reports in `workspace`, without the lint's name.
fn lint_keys(workspace: &Path, lint: &str) -> Vec<String> {
    let prefix = format!("{lint} ");
    keys(workspace)
        .into_iter()
        .filter_map(|key| key.strip_prefix(&prefix).map(str::to_owned))
        .collect()
}

/// For each `(family, variant, expected keys)`, the pass-through-chain keys reported.
fn assert_chain_keys(cases: &[(&str, &str, &[&str])]) {
    for &(family, variant, expected) in cases {
        let test = format!("{family}-{variant}");
        let keys = lint_keys(
            &workspace(family, Some(variant), &test),
            "pass-through-chain",
        );
        assert_eq!(keys, expected, "{family}/{variant}");
    }
}

#[test]
fn chains_on_two_generic_impls_get_distinct_stable_keys() {
    let family = "pass_through_chain_rust";
    let both = workspace(family, Some("two_generic_impls"), "ptc-two-generic-impls");
    let first = run_without_path(&both, &["--json"]);
    assert_eq!(first.code, Some(1), "{}", first.stderr);
    for _ in 0..8 {
        let again = run_without_path(&both, &["--json"]);
        assert_eq!(
            again.stdout, first.stdout,
            "the report changed between runs"
        );
    }
    let json: serde_json::Value = serde_json::from_str(&first.stdout).unwrap();
    let keys: std::collections::BTreeSet<&str> = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["lint"] == "pass-through-chain")
        .map(|finding| finding["key"].as_str().unwrap())
        .collect();
    assert_eq!(
        keys.len(),
        2,
        "each impl's chain needs its own key: {keys:?}"
    );

    // The base has only the `Foo<u8>` chain; allowing it must not allow `Foo<u16>`'s.
    let base = workspace(family, None, "ptc-two-generic-impls-base");
    let allow = base.with_extension("allow");
    let allow = allow.to_str().unwrap();
    assert_eq!(run(&base, &["--update-allow", allow]).code, Some(0));
    let allowed = run(&both, &["--allow", allow]);
    assert_eq!(
        allowed.code,
        Some(1),
        "the new Foo<u16> chain was hidden by the Foo<u8> entry"
    );
}

#[test]
fn a_chain_ending_in_an_abstract_method_is_not_reported() {
    assert_chain_keys(&[
        ("pass_through_chain_rust", "dyn_trait_terminal", &[]),
        ("pass_through_chain_python", "abstract_terminal", &[]),
    ]);
}

#[test]
fn awaited_chains_are_reported_like_plain_ones() {
    assert_chain_keys(&[
        (
            "pass_through_chain_rust",
            "await",
            &["pass_through_chain_rust::quote"],
        ),
        (
            "pass_through_chain_typescript",
            "await",
            &["web/src/main::quote"],
        ),
        ("pass_through_chain_python", "await", &["app.main::quote"]),
    ]);
}

#[test]
fn rust_chains_written_with_return_or_self_paths_are_reported() {
    assert_chain_keys(&[
        (
            "pass_through_chain_rust",
            "return_statement",
            &["pass_through_chain_rust::quote"],
        ),
        (
            "pass_through_chain_rust",
            "self_path",
            &["pass_through_chain_rust::Pricing::quote"],
        ),
    ]);
}

#[test]
fn python_keyword_and_star_argument_forwarders_form_a_chain() {
    assert_chain_keys(&[
        (
            "pass_through_chain_python",
            "keywords",
            &["app.main::quote"],
        ),
        (
            "pass_through_chain_python",
            "star_args",
            &["app.main::quote"],
        ),
    ]);
}

#[test]
fn feature_envy_reports_a_stable_scoped_diagnostic() {
    let fixture = "feature_envy";
    let base = workspace(fixture, None, "feature-envy-base");
    let key = "feature_envy::measure";
    let reported = run_without_path(&base, &[fixture, "--json"]);
    assert_eq!(reported.code, Some(1), "{}", reported.stderr);
    let json: serde_json::Value = serde_json::from_str(&reported.stdout).unwrap();
    assert_eq!(json["count"], 1);
    let finding = &json["diagnostics"][0];
    assert_eq!(finding["lint"], "feature-envy");
    assert_eq!(finding["key"], key);
    assert_eq!(finding["file"], "src/lib.rs");
    assert_eq!(finding["line"], 7);

    let text = run(&base, &[]);
    assert_eq!(text.code, Some(1));
    assert!(text.stdout.contains("feature-envy"));

    let sarif = run(&base, &["--sarif"]);
    let json: serde_json::Value = serde_json::from_str(&sarif.stdout).unwrap();
    assert_eq!(json["runs"][0]["results"][0]["ruleId"], "feature-envy");

    let unrelated = workspace(fixture, Some("unrelated"), "feature-envy-unrelated");
    assert_eq!(keys(&unrelated), [format!("feature-envy {key}")]);

    let fixed = workspace(fixture, Some("fix"), "feature-envy-fix");
    assert!(keys(&fixed).is_empty());
}

fn feature_envy_findings(fixture: &str, variant: Option<&str>) -> Vec<serde_json::Value> {
    let test = format!("{fixture}-{}", variant.unwrap_or("base"));
    let directory = workspace(fixture, variant, &test);
    let result = run_without_path(&directory, &["--json"]);
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["lint"] == "feature-envy")
        .cloned()
        .collect()
}

#[test]
fn two_from_impls_of_one_type_get_distinct_stable_keys() {
    let directory = workspace(
        "feature_envy_owners",
        Some("two_from_impls"),
        "feature-envy-two-from-impls",
    );
    let first = run_without_path(&directory, &["--json"]);
    for _ in 0..8 {
        let again = run_without_path(&directory, &["--json"]);
        assert_eq!(
            again.stdout, first.stdout,
            "the report changed between runs"
        );
    }
    let report: serde_json::Value = serde_json::from_str(&first.stdout).unwrap();
    let mut keys: Vec<&str> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["lint"] == "feature-envy")
        .map(|finding| finding["key"].as_str().unwrap())
        .collect();
    let reported = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), reported, "duplicate keys: {keys:?}");
}

#[test]
fn functions_using_their_own_modules_items_are_not_envious() {
    // An enum or struct of the function's own module, and a method calling
    // its own module's helpers, are the function's own business.
    let envious: Vec<_> = ["own_enum", "own_struct", "own_module_helpers"]
        .into_iter()
        .map(|variant| {
            (
                variant,
                feature_envy_findings("feature_envy_owners", Some(variant)),
            )
        })
        .filter(|(_, findings)| !findings.is_empty())
        .collect();
    assert!(envious.is_empty(), "{envious:#?}");
}

#[test]
fn building_a_foreign_struct_literal_is_not_envy_in_rust_or_go() {
    let rust = feature_envy_findings("feature_envy_owners", Some("struct_literal"));
    let go = feature_envy_findings("feature_envy_go_literal", None);
    assert_eq!(rust.len(), go.len(), "rust: {rust:#?}\ngo: {go:#?}");
    assert!(rust.is_empty(), "{rust:#?}");
}

#[test]
fn functions_that_operate_on_their_parameter_are_not_envious() {
    // Conversions, visitors and matches over a foreign enum must name the
    // parameter's members; they cannot live with the parameter's type.
    let mut envious: Vec<_> = ["two_from_impls", "visitor", "foreign_match"]
        .into_iter()
        .map(|variant| {
            (
                variant,
                feature_envy_findings("feature_envy_owners", Some(variant)),
            )
        })
        .collect();
    envious.push((
        "from_dto",
        feature_envy_findings("feature_envy_python", None),
    ));
    envious.retain(|(_, findings)| !findings.is_empty());
    assert!(envious.is_empty(), "{envious:#?}");
}

#[test]
fn typescript_functions_envying_an_interface_or_type_alias_are_reported() {
    let findings = feature_envy_findings("feature_envy_typescript", None);
    let keys: Vec<&str> = findings
        .iter()
        .map(|finding| finding["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["web/src/app::area", "web/src/app::vol"]);
}

#[test]
fn the_repository_passes_its_own_checks() {
    let result = run_without_path(Path::new(env!("CARGO_MANIFEST_DIR")), &["--json"]);
    assert_eq!(result.code, Some(0), "{}", result.stdout);
}

#[test]
fn a_go_method_naming_its_receiver_type_can_still_envy_another_type() {
    let findings = feature_envy_findings("feature_envy_go_literal", Some("receiver"));
    let keys: Vec<&str> = findings
        .iter()
        .map(|finding| finding["key"].as_str().unwrap())
        .collect();
    assert_eq!(keys, ["example.com/demo/app::Report::Sum"]);
}

#[test]
fn hollow_test_reports_each_frontend_and_preserves_allow_keys() {
    let family = "hollow_test";
    let base = workspace(family, None, family);
    let result = run_without_path(&base, &["--json"]);
    assert_eq!(result.code, Some(1), "{}", result.stderr);
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let findings = report["diagnostics"].as_array().unwrap();
    let expected = [
        ("src/lib.rs", 10, "tests::tautological_total"),
        ("go_case/compute_test.go", 5, "TestIgnoresTotal"),
        (
            "sample_python/test_compute.py",
            7,
            "Cases::test_compares_local_data",
        ),
        ("web/compute.test.ts", 5, "asserts a canned response"),
    ];
    assert_eq!(findings.len(), expected.len(), "{findings:#?}");
    for (file, line, subject) in expected {
        assert!(
            findings.iter().any(|d| d["lint"] == "hollow-test"
                && d["file"] == file
                && d["line"] == line
                && d["key"] == format!("{file}::{subject}")),
            "{findings:#?}"
        );
    }

    let result = run(&base, &["sample_rust"]);
    assert_eq!(result.code, Some(1));
    assert_eq!(result.stdout.matches("error[hollow-test]").count(), 1);

    let result = run(&base, &["--sarif"]);
    assert_eq!(result.code, Some(1));
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    assert_eq!(
        report["runs"][0]["tool"]["driver"]["rules"][7]["id"],
        "hollow-test"
    );
    assert!(
        report["runs"][0]["results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["ruleId"] == "hollow-test" && d["ruleIndex"] == 7)
    );

    assert_eq!(variant_keys(family, Some("shifted")), keys(&base));
    assert!(variant_keys(family, Some("fixed")).is_empty());
}

fn hollow_keys(variant: &str) -> Vec<String> {
    let test = format!("hollow_test_probes-{variant}");
    let probe = workspace("hollow_test_probes", Some(variant), &test);
    let result = run_without_path(&probe, &["--json"]);
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["lint"] == "hollow-test")
        .map(|d| d["key"].as_str().unwrap().to_owned())
        .collect()
}

fn hollow_variants(variants: &[&str]) -> Vec<(String, Vec<String>)> {
    variants
        .iter()
        .map(|variant| (variant.to_string(), hollow_keys(variant)))
        .filter(|(_, keys)| !keys.is_empty())
        .collect()
}

#[test]
fn hollow_test_probe_base_without_tests_is_clean() {
    let base = workspace("hollow_test_probes", None, "hollow_test_probes-base");
    let result = run_without_path(&base, &["--json"]);
    assert_eq!(result.code, Some(0), "{}", result.stdout);
}

#[test]
fn a_chained_expect_matcher_counts_as_an_assertion() {
    assert_eq!(hollow_keys("chained_expect"), Vec::<String>::new());
}

#[test]
fn testify_assertions_count_as_assertions() {
    assert_eq!(hollow_keys("testify"), Vec::<String>::new());
}

#[test]
fn pytest_raises_counts_as_an_expected_error_check() {
    assert_eq!(hollow_keys("pytest_raises"), Vec::<String>::new());
}

#[test]
fn a_helper_asserting_on_its_parameter_verifies_the_production_value() {
    let hollow = hollow_variants(&[
        "rust_local_helper",
        "rust_common_helper",
        "go_helper",
        "python_local_helper",
        "python_imported_helper",
    ]);
    assert!(hollow.is_empty(), "{hollow:#?}");
}

#[test]
fn a_django_test_client_response_is_production_behavior() {
    assert_eq!(hollow_keys("django_client"), Vec::<String>::new());
}

#[test]
fn a_patched_mock_parameter_is_verified_after_production_code_uses_it() {
    assert_eq!(hollow_keys("patched_mock"), Vec::<String>::new());
}

#[test]
fn snapshot_and_property_assertion_macros_count_as_assertions() {
    assert_eq!(hollow_keys("assertion_macros"), Vec::<String>::new());
}

#[test]
fn a_go_failure_guarded_by_switch_or_early_return_counts_as_an_assertion() {
    assert_eq!(hollow_keys("go_control_flow"), Vec::<String>::new());
}

#[test]
fn a_directly_invoked_vi_fn_mock_is_hollow() {
    assert_eq!(
        hollow_keys("direct_mock"),
        ["web/mock.test.ts::direct mock invoke"]
    );
}

#[test]
fn tests_registered_by_each_concurrent_rstest_or_camel_case_are_checked() {
    let variants = [
        "test_each",
        "it_concurrent",
        "rstest",
        "unittest_camel_case",
    ];
    let missed: Vec<&str> = variants
        .into_iter()
        .filter(|variant| hollow_keys(variant).len() != 1)
        .collect();
    assert!(missed.is_empty(), "no hollow test found in {missed:?}");
}

#[test]
fn a_hollow_test_keeps_its_key_when_its_module_moves() {
    let keys_by_module = |variant: &str| {
        let test = format!("hollow_test_probes-{variant}");
        let probe = workspace("hollow_test_probes", Some(variant), &test);
        let source = std::fs::read_to_string(probe.join("src/lib.rs")).unwrap();
        let lines: Vec<&str> = source.lines().collect();
        let result = run_without_path(&probe, &["--json"]);
        let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
        let mut pairs: Vec<(String, String)> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| {
                let line = d["line"].as_u64().unwrap() as usize;
                let module = lines[..line]
                    .iter()
                    .rev()
                    .find_map(|text| text.strip_prefix("mod "))
                    .unwrap()
                    .trim_end_matches(" {")
                    .to_owned();
                (module, d["key"].as_str().unwrap().to_owned())
            })
            .collect();
        pairs.sort();
        pairs
    };
    let in_order = keys_by_module("modules_in_order");
    assert_eq!(in_order.len(), 2, "{in_order:#?}");
    assert_eq!(in_order, keys_by_module("modules_swapped"));
}

#[test]
fn a_decorated_test_method_key_names_its_class() {
    assert_eq!(
        hollow_keys("patched_hollow"),
        ["probe_python/test_send.py::Sending::test_send_without_checking"]
    );
}

#[test]
fn clock_and_hollow_test_coexist_in_cli_and_sarif() {
    let workspace = workspace("hollow_test", None, "clock-and-hollow-test");
    write(
        &workspace,
        "tests/clock.rs",
        "#[test]\nfn waits() { std::thread::sleep(std::time::Duration::from_millis(1)); }\n",
    );
    let help = run(&workspace, &["--help"]);
    for lint in ["time-in-test", "hollow-test"] {
        assert!(help.stdout.contains(lint));
    }
    let result = run(&workspace, &["--sarif"]);
    assert_eq!(result.code, Some(1), "{}", result.stderr);
    let json: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let rules = json["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();
    let results = json["runs"][0]["results"].as_array().unwrap();
    for lint in ["time-in-test", "hollow-test"] {
        assert!(rules.iter().any(|rule| rule["id"] == lint));
        assert!(results.iter().any(|result| result["ruleId"] == lint));
    }
    let allow = workspace.join("both.allow");
    let allow = allow.to_str().unwrap();
    assert_eq!(run(&workspace, &["--update-allow", allow]).code, Some(0));
    assert_eq!(run(&workspace, &["--allow", allow]).code, Some(0));
}

#[test]
fn disconnected_modules_keep_the_same_key_until_entities_connect() {
    for (variant, expected) in [
        (None, true),
        (Some("unrelated"), true),
        (Some("connected"), false),
    ] {
        let directory = workspace("junk_drawer", variant, "junk-drawer");
        let result = run_without_path(&directory, &["--json", "junk_drawer_fixture::drawer"]);
        assert_eq!(result.code, Some(i32::from(expected)), "{}", result.stderr);
        let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
        let diagnostics = report["diagnostics"].as_array().unwrap();
        assert_eq!(diagnostics.len(), usize::from(expected));
        if expected {
            assert_eq!(diagnostics[0]["lint"], "junk-drawer");
            assert_eq!(diagnostics[0]["key"], "junk_drawer_fixture::drawer");
            assert_eq!(diagnostics[0]["file"], "src/drawer.rs");
            assert_eq!(diagnostics[0]["line"], 1);
        }
    }
}

fn junk_drawer_findings(variant: &str) -> Vec<serde_json::Value> {
    let test = format!("junk-drawer-groups-{variant}");
    let directory = workspace("junk_drawer_groups", Some(variant), &test);
    let result = run_without_path(&directory, &["--json"]);
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["lint"] == "junk-drawer")
        .cloned()
        .collect()
}

#[test]
fn a_trait_and_its_implementors_form_one_group() {
    let findings = junk_drawer_findings("trait_impls");
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn functions_sharing_a_type_from_another_module_form_one_group() {
    let findings = junk_drawer_findings("foreign_type");
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn private_items_used_by_child_modules_are_not_an_external_interface() {
    let findings = junk_drawer_findings("child_consumers");
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn an_inline_junk_drawer_is_reported_at_its_declaration() {
    let findings = junk_drawer_findings("inline_module");
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0]["key"], "junk_drawer_groups::util");
    assert_eq!(findings[0]["file"], "src/lib.rs");
    assert_eq!(findings[0]["line"], 5);
}

#[test]
fn unrelated_helpers_sharing_an_error_type_are_still_a_junk_drawer() {
    let findings = junk_drawer_findings("shared_error");
    assert_eq!(findings.len(), 1, "{findings:#?}");
    assert_eq!(findings[0]["key"], "junk_drawer_groups::util");
}

#[test]
fn clock_and_junk_drawer_coexist_in_cli_and_sarif() {
    let workspace = workspace("junk_drawer", None, "clock-and-junk-drawer");
    write(
        &workspace,
        "tests/clock.rs",
        "#[test]\nfn waits() { std::thread::sleep(std::time::Duration::from_millis(1)); }\n",
    );
    let help = run(&workspace, &["--help"]);
    for lint in ["time-in-test", "junk-drawer"] {
        assert!(help.stdout.contains(lint));
    }
    let result = run(&workspace, &["--sarif"]);
    assert_eq!(result.code, Some(1), "{}", result.stderr);
    let json: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let rules = json["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();
    let results = json["runs"][0]["results"].as_array().unwrap();
    for lint in ["time-in-test", "junk-drawer"] {
        assert!(rules.iter().any(|rule| rule["id"] == lint));
        assert!(results.iter().any(|result| result["ruleId"] == lint));
    }
    let allow = workspace.join("both.allow");
    let allow = allow.to_str().unwrap();
    assert_eq!(run(&workspace, &["--update-allow", allow]).code, Some(0));
    assert_eq!(run(&workspace, &["--allow", allow]).code, Some(0));
}

#[test]
fn parrot_comment_flags_adjacent_repetition_and_keeps_explaining_comments() {
    let base = workspace("parrot_comment", None, "parrot-comment");
    let scope = "comment_fixture";
    let key = "src/lib.rs:retry_delay:Increment attempts.:1";
    let report = run_without_path(&base, &["--json", scope]);
    assert_eq!(report.code, Some(1), "{}", report.stderr);
    let json: serde_json::Value = serde_json::from_str(&report.stdout).unwrap();
    assert_eq!(json["count"], 1);
    let diagnostic = &json["diagnostics"][0];
    assert_eq!(diagnostic["lint"], "parrot-comment");
    assert_eq!(diagnostic["key"], key);
    assert_eq!(diagnostic["file"], "src/lib.rs");
    assert_eq!(diagnostic["line"], 2);

    let sarif = run(&base, &["--sarif", scope]);
    let json: serde_json::Value = serde_json::from_str(&sarif.stdout).unwrap();
    assert_eq!(json["runs"][0]["results"][0]["ruleId"], "parrot-comment");

    assert_eq!(
        variant_keys("parrot_comment", Some("unrelated")),
        [format!("parrot-comment {key}")]
    );
    assert!(variant_keys("parrot_comment", Some("fixed")).is_empty());
}

fn parrot_comments(workspace: &Path, arguments: &[&str]) -> (Option<i32>, Vec<serde_json::Value>) {
    let mut arguments = arguments.to_vec();
    arguments.push("--json");
    let report = run_without_path(workspace, &arguments);
    let json: serde_json::Value = serde_json::from_str(&report.stdout).unwrap();
    let diagnostics = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|diagnostic| diagnostic["lint"] == "parrot-comment")
        .cloned()
        .collect();
    (report.code, diagnostics)
}

#[test]
fn a_repeated_parrot_comment_added_below_an_allowed_one_is_reported_at_its_own_line() {
    let base = workspace("parrot_comment", None, "parrot-comment-allowed-once");
    let allow = base.join("allow");
    assert_eq!(
        run(&base, &["--update-allow", allow.to_str().unwrap()]).code,
        Some(0)
    );
    let repeated = workspace(
        "parrot_comment",
        Some("repeated"),
        "parrot-comment-repeated",
    );
    let (code, diagnostics) = parrot_comments(&repeated, &["--allow", allow.to_str().unwrap()]);
    assert_eq!(code, Some(1));
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic["file"], "src/lib.rs");
    assert_eq!(diagnostic["line"], 6, "the allowed comment is on line 2");
    assert_eq!(
        diagnostic["key"],
        "src/lib.rs:retry_delay:Increment attempts.:2"
    );
}

#[test]
fn a_parrot_comment_on_the_first_statement_of_a_block_is_reported() {
    // The comment explaining why, in each fixture, stays clean.
    let cases = [
        ("parrot_comment_python", "app/counter.py", vec![2, 10]),
        ("parrot_comment_go", "app/total.go", vec![4]),
    ];
    let mut outcomes = Vec::new();
    for (family, file, _) in &cases {
        let base = workspace(family, None, family);
        let (code, diagnostics) = parrot_comments(&base, &[]);
        let mut found: Vec<u64> = diagnostics
            .iter()
            .inspect(|diagnostic| assert_eq!(diagnostic["file"], *file))
            .map(|diagnostic| diagnostic["line"].as_u64().unwrap())
            .collect();
        found.sort();
        outcomes.push((*family, code, found));
    }
    let expected: Vec<_> = cases
        .iter()
        .map(|(family, _, lines)| (*family, Some(1), lines.clone()))
        .collect();
    assert_eq!(outcomes, expected);
}

#[test]
fn a_parrot_comment_above_a_typescript_let_declaration_is_reported() {
    let base = workspace(
        "parrot_comment_typescript",
        None,
        "parrot-comment-typescript",
    );
    let (code, diagnostics) = parrot_comments(&base, &[]);
    assert_eq!(code, Some(1));
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    let diagnostic = &diagnostics[0];
    assert_eq!(diagnostic["file"], "src/count.ts");
    assert_eq!(
        diagnostic["line"], 3,
        "`set count` above `const total` is clean"
    );
    assert_eq!(diagnostic["key"], "src/count.ts:start:set count:1");
}

#[test]
fn clock_and_parrot_comment_coexist_in_cli_and_sarif() {
    let workspace = workspace("parrot_comment", None, "clock-and-parrot-comment");
    write(
        &workspace,
        "tests/clock.rs",
        "#[test]\nfn waits() { std::thread::sleep(std::time::Duration::from_millis(1)); }\n",
    );
    let help = run(&workspace, &["--help"]);
    for lint in ["time-in-test", "parrot-comment"] {
        assert!(help.stdout.contains(lint));
    }
    let result = run(&workspace, &["--sarif"]);
    assert_eq!(result.code, Some(1), "{}", result.stderr);
    let json: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let rules = json["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();
    let results = json["runs"][0]["results"].as_array().unwrap();
    for lint in ["time-in-test", "parrot-comment"] {
        assert!(rules.iter().any(|rule| rule["id"] == lint));
        assert!(results.iter().any(|result| result["ruleId"] == lint));
    }
    let allow = workspace.join("both.allow");
    let allow = allow.to_str().unwrap();
    assert_eq!(run(&workspace, &["--update-allow", allow]).code, Some(0));
    assert_eq!(run(&workspace, &["--allow", allow]).code, Some(0));
}

#[test]
fn silent_fallback_reports_each_frontend_and_preserves_allow_keys() {
    let family = "silent_fallback";
    let base = workspace(family, None, family);
    let result = run_without_path(&base, &["--json"]);
    assert_eq!(result.code, Some(1), "{}", result.stderr);
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let findings = report["diagnostics"].as_array().unwrap();
    let expected = [
        ("src/lib.rs", 2, "bad::fallback"),
        ("go_case/failure.go", 7, "Bad::fallback"),
        ("sample_python/failure.py", 4, "bad::fallback"),
        ("web/failure.ts", 2, "bad::fallback"),
    ];
    assert_eq!(findings.len(), expected.len(), "{findings:#?}");
    for (file, line, subject) in expected {
        assert!(
            findings.iter().any(|d| d["lint"] == "silent-fallback"
                && d["file"] == file
                && d["line"] == line
                && d["key"] == format!("{file}::{subject}")),
            "{findings:#?}"
        );
    }

    let result = run(&base, &["sample_rust"]);
    assert_eq!(result.code, Some(1));
    assert_eq!(result.stdout.matches("error[silent-fallback]").count(), 1);

    let result = run(&base, &["--sarif"]);
    assert_eq!(result.code, Some(1));
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    assert_eq!(
        report["runs"][0]["tool"]["driver"]["rules"][7]["id"],
        "silent-fallback"
    );
    assert!(
        report["runs"][0]["results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["ruleId"] == "silent-fallback" && d["ruleIndex"] == 7)
    );

    assert_eq!(variant_keys(family, Some("shifted")), keys(&base));
    assert!(variant_keys(family, Some("fixed")).is_empty());
}

fn lint_findings(
    family: &str,
    variant: &str,
    lint: &str,
) -> (Option<i32>, Vec<(String, u64, String)>) {
    let copy = workspace(
        family,
        Some(variant),
        &format!("findings-{family}-{variant}"),
    );
    let result = run_without_path(&copy, &["--json"]);
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let mut findings: Vec<(String, u64, String)> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["lint"] == lint)
        .map(|d| {
            (
                d["file"].as_str().unwrap().to_owned(),
                d["line"].as_u64().unwrap(),
                d["key"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    findings.sort();
    (result.code, findings)
}

fn finding(file: &str, line: u64, subject: &str) -> (String, u64, String) {
    (file.to_owned(), line, format!("{file}::{subject}"))
}

#[test]
fn unwrap_or_on_a_user_parse_method_returning_option_is_not_a_silent_fallback() {
    let found = lint_findings(
        "silent_fallback_cases",
        "rust_option_parse",
        "silent-fallback",
    );
    assert_eq!(found, (Some(0), Vec::new()));
}

#[test]
fn a_python_tuple_of_narrow_exceptions_is_not_a_broad_fallback() {
    let found = lint_findings(
        "silent_fallback_cases",
        "python_narrow_tuple",
        "silent-fallback",
    );
    assert_eq!(found, (Some(0), Vec::new()));
}

#[test]
fn a_python_tuple_containing_os_error_is_a_broad_fallback() {
    let found = lint_findings(
        "silent_fallback_cases",
        "python_os_error_tuple",
        "silent-fallback",
    );
    assert_eq!(
        found,
        (
            Some(1),
            vec![finding(
                "sample_python/lookup.py",
                4,
                "snapshot_size::fallback"
            )]
        )
    );
}

#[test]
fn a_go_error_branch_returning_only_a_nil_error_is_not_a_silent_fallback() {
    let found = lint_findings("silent_fallback_cases", "go_nil_error", "silent-fallback");
    assert_eq!(found, (Some(0), Vec::new()));
}

#[test]
fn rust_bool_literal_defaults_for_errors_are_silent_fallbacks() {
    let found = lint_findings(
        "silent_fallback_cases",
        "rust_bool_default",
        "silent-fallback",
    );
    let expected = vec![
        finding("src/lib.rs", 2, "verbose::fallback"),
        finding("src/lib.rs", 8, "quiet::fallback"),
    ];
    assert_eq!(found, (Some(1), expected));
}

#[test]
fn js_catch_returning_an_empty_object_or_undefined_is_a_silent_fallback() {
    let found = lint_findings(
        "silent_fallback_cases",
        "js_object_undefined",
        "silent-fallback",
    );
    let expected = vec![
        finding("web/load.ts", 2, "settings::fallback"),
        finding("web/load.ts", 6, "profile::fallback"),
    ];
    assert_eq!(found, (Some(1), expected));
}

#[test]
fn a_go_method_error_replaced_by_a_literal_is_a_silent_fallback() {
    let found = lint_findings(
        "silent_fallback_cases",
        "go_method_source",
        "silent-fallback",
    );
    assert_eq!(
        found,
        (
            Some(1),
            vec![finding("go_case/store.go", 11, "Count::fallback")]
        )
    );
}

#[test]
fn an_env_var_parse_chain_with_a_literal_default_is_a_silent_fallback() {
    let found = lint_findings("silent_fallback_cases", "rust_env_chain", "silent-fallback");
    assert_eq!(
        found,
        (Some(1), vec![finding("src/lib.rs", 2, "port::fallback")])
    );
}

#[test]
fn a_source_file_that_is_not_utf8_is_still_checked() {
    let found = lint_findings(
        "silent_fallback_cases",
        "python_latin1_source",
        "silent-fallback",
    );
    assert_eq!(
        found,
        (
            Some(1),
            vec![finding("sample_python/legacy.py", 5, "load::fallback")]
        )
    );
}

#[test]
fn speculative_abstraction_reports_its_declaration_until_fixed() {
    for (variant, line) in [
        (None, Some(1)),
        (Some("unrelated"), Some(2)),
        (Some("test_double"), None),
    ] {
        let directory = workspace(
            "speculative_abstraction",
            variant,
            "speculative_abstraction",
        );
        let rule = "speculative-abstraction";
        let result = run_without_path(&directory, &["--json", "speculative_abstraction_fixture"]);
        assert!(matches!(result.code, Some(0 | 1)), "{}", result.stderr);
        let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
        let diagnostics: Vec<_> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|diagnostic| diagnostic["lint"] == rule)
            .collect();
        assert_eq!(diagnostics.len(), usize::from(line.is_some()));
        if let Some(line) = line {
            assert_eq!(
                diagnostics[0]["key"],
                "speculative_abstraction_fixture::Estimate"
            );
            assert_eq!(diagnostics[0]["file"], "src/lib.rs");
            assert_eq!(diagnostics[0]["line"], line);
        }
    }
}

#[test]
fn contracts_only_count_structurally_compatible_methods() {
    let directory = workspace("speculative_abstraction", None, "contract-method-scope");
    for (language, path, line) in [
        ("go", "golocal/rate.go", 3),
        ("typescript", "web/rate.ts", 1),
    ] {
        let result = run_without_path(&directory, &["--json", "--lang", language]);
        assert_eq!(result.code, Some(1), "{}", result.stderr);
        let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
        let diagnostics = report["diagnostics"].as_array().unwrap();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0]["lint"], "speculative-abstraction");
        assert_eq!(diagnostics[0]["file"], path);
        assert_eq!(diagnostics[0]["line"], line);
        assert!(
            diagnostics[0]["message"]
                .as_str()
                .unwrap()
                .ends_with("(found 1)")
        );
    }
}

fn rule_keys(family: &str, variant: &str, rule: &str) -> Vec<String> {
    let directory = workspace(family, Some(variant), &format!("{family}-{variant}"));
    let result = run_without_path(&directory, &["--json"]);
    assert!(matches!(result.code, Some(0 | 1)), "{}", result.stderr);
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let mut keys: Vec<String> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|diagnostic| diagnostic["lint"] == rule)
        .map(|diagnostic| diagnostic["key"].as_str().unwrap().to_owned())
        .collect();
    keys.sort();
    keys
}

fn unexpected_keys(family: &str, rule: &str, cases: &[(&str, &[&str])]) -> Vec<String> {
    cases
        .iter()
        .filter_map(|&(variant, expected)| {
            let found = rule_keys(family, variant, rule);
            (found != expected)
                .then(|| format!("{variant}: expected {expected:?}, found {found:?}"))
        })
        .collect()
}

#[test]
fn rust_impls_on_primitives_str_blankets_and_macros_count_as_implementations() {
    let wrong = unexpected_keys(
        "contract_shapes",
        CONTRACT,
        &[
            ("primitive_impls", &[]),
            ("str_impls", &[]),
            ("blanket_impl", &[]),
            ("macro_impls", &[]),
        ],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn several_impls_on_one_type_count_as_separate_implementations() {
    let wrong = unexpected_keys(
        "contract_shapes",
        CONTRACT,
        &[
            ("generic_trait_arguments", &[]),
            ("reference_and_box_impls", &[]),
        ],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn contracts_without_methods_are_not_speculative() {
    let wrong = unexpected_keys(
        "contract_shapes",
        CONTRACT,
        &[
            ("data_interface", &[]),
            ("type_constraint", &[]),
            ("empty_interface", &[]),
            ("data_protocol", &[]),
        ],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn generic_structural_contracts_match_their_instantiations() {
    let wrong = unexpected_keys(
        "contract_shapes",
        CONTRACT,
        &[
            ("typescript_generic_interface", &[]),
            ("go_generic_interface", &[]),
            ("python_generic_protocol", &[]),
        ],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn typescript_structural_matches_include_literals_property_signatures_callables_and_optional_parameters()
 {
    let wrong = unexpected_keys(
        "contract_shapes",
        CONTRACT,
        &[
            ("object_literal_implementations", &[]),
            ("property_signature", &[]),
            ("callable_interface", &[]),
            ("optional_extra_parameter", &[]),
        ],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn go_contracts_resolve_embedded_interfaces_and_promoted_methods() {
    let wrong = unexpected_keys(
        "contract_shapes",
        CONTRACT,
        &[("embedded_interfaces", &[]), ("promoted_methods", &[])],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn internal_contracts_with_one_implementation_are_reported_however_declared() {
    let wrong = unexpected_keys(
        "contract_shapes",
        CONTRACT,
        &[
            (
                "pub_trait_in_private_module",
                &["contract_shapes::engine::Rate"],
            ),
            ("abcmeta_contract", &["pyshapes.rate::_Rate"]),
            (
                "type_alias_contract",
                &["contract-shapes/web/rate::RateSource"],
            ),
        ],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn rust_contract_visibility_follows_public_modules_and_reexports() {
    let directory = workspace("rust_contract_visibility", None, "rust-contract-visibility");
    let result = run_without_path(&directory, &["--json"]);
    assert!(matches!(result.code, Some(0 | 1)), "{}", result.stderr);
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let mut keys: Vec<_> = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|diagnostic| diagnostic["lint"] == "speculative-abstraction")
        .map(|diagnostic| diagnostic["key"].as_str().unwrap())
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "rust_contract_visibility::hidden::ParentRestricted",
            "rust_contract_visibility::hidden::Restricted",
            "rust_contract_visibility::hidden::SeparateInternal",
            "rust_contract_visibility::hidden::crate_only::RestrictedModule",
            "rust_contract_visibility::hidden::inner::private_nested::NestedInternal",
            "rust_contract_visibility::inline_hidden::InlineInternal",
        ]
    );
}

#[test]
fn structural_clone_reports_one_group_and_preserves_different_external_calls() {
    let base = workspace("structural_clone", None, "structural-clone");
    let key = "src/arrivals.rs::inbound | src/departures.rs::outbound";
    let report = run_without_path(&base, &["--json", "clone_fixture::arrivals"]);
    assert_eq!(report.code, Some(1), "{}", report.stderr);
    let json: serde_json::Value = serde_json::from_str(&report.stdout).unwrap();
    assert_eq!(json["count"], 1);
    let diagnostic = &json["diagnostics"][0];
    assert_eq!(diagnostic["lint"], "structural-clone");
    assert_eq!(diagnostic["key"], key);
    assert_eq!(diagnostic["file"], "src/arrivals.rs");
    assert_eq!(diagnostic["line"], 1);
    assert_eq!(
        diagnostic["notes"][0],
        "src/departures.rs:1:1: copied in `outbound`"
    );

    let sarif = run(&base, &["--sarif"]);
    let json: serde_json::Value = serde_json::from_str(&sarif.stdout).unwrap();
    assert_eq!(json["runs"][0]["results"][0]["ruleId"], "structural-clone");
    assert_eq!(
        variant_keys("structural_clone", Some("unrelated")),
        [format!("structural-clone {key}")]
    );
    assert!(variant_keys("structural_clone", Some("fixed")).is_empty());
}

fn clone_keys(variant: &str) -> Vec<String> {
    let test = format!("structural_clone_probes-{variant}");
    let probe = workspace("structural_clone_probes", Some(variant), &test);
    let result = run_without_path(&probe, &["--json"]);
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["lint"] == "structural-clone")
        .map(|d| d["key"].as_str().unwrap().to_owned())
        .collect()
}

fn unreported_clones(variants: &[&'static str]) -> Vec<(&'static str, Vec<String>)> {
    variants
        .iter()
        .map(|variant| (*variant, clone_keys(variant)))
        .filter(|(_, keys)| keys.len() != 1)
        .collect()
}

#[test]
fn structural_clone_probe_base_has_no_clones() {
    let base = workspace(
        "structural_clone_probes",
        None,
        "structural_clone_probes-base",
    );
    let result = run_without_path(&base, &["--json"]);
    assert!(
        !result.stdout.contains("structural-clone"),
        "{}",
        result.stdout
    );
}

#[test]
fn string_and_docstring_lines_do_not_count_toward_the_clone_threshold() {
    let reported: Vec<_> = ["rust_multiline_string", "python_docstring"]
        .into_iter()
        .map(|variant| (variant, clone_keys(variant)))
        .filter(|(_, keys)| !keys.is_empty())
        .collect();
    assert!(reported.is_empty(), "{reported:#?}");
}

#[test]
fn a_clone_containing_a_closure_lambda_or_arrow_is_still_reported() {
    let missed = unreported_clones(&["rust_closure", "ts_arrow", "python_lambda"]);
    assert!(missed.is_empty(), "{missed:#?}");
}

#[test]
fn a_clone_that_shadows_a_local_is_still_reported() {
    assert_eq!(
        clone_keys("rust_shadowing"),
        ["src/a.rs::first | src/b.rs::second"]
    );
}

#[test]
fn clones_with_renamed_pattern_binders_still_match() {
    let missed = unreported_clones(&[
        "rust_if_let",
        "python_comprehension",
        "python_with_as",
        "ts_destructuring",
        "ts_catch",
    ]);
    assert!(missed.is_empty(), "{missed:#?}");
}

#[test]
fn the_clone_threshold_is_more_than_twenty_code_lines_in_every_language() {
    let counts: Vec<(&str, usize)> = [
        "rust_20_lines",
        "rust_21_lines",
        "python_20_lines",
        "python_21_lines",
    ]
    .into_iter()
    .map(|variant| (variant, clone_keys(variant).len()))
    .collect();
    assert_eq!(
        counts,
        [
            ("rust_20_lines", 0),
            ("rust_21_lines", 1),
            ("python_20_lines", 0),
            ("python_21_lines", 1),
        ]
    );
}

#[test]
fn go_method_clone_keys_name_each_member_distinctly() {
    let keys = clone_keys("go_receivers");
    assert_eq!(keys.len(), 1, "{keys:#?}");
    let mut members: Vec<&str> = keys[0].split(" | ").collect();
    assert_eq!(members.len(), 3, "{}", keys[0]);
    members.sort();
    members.dedup();
    assert_eq!(members.len(), 3, "members share a name in {}", keys[0]);
}

#[test]
fn swallowed_error_reports_each_frontend_and_preserves_allow_keys() {
    let family = "swallowed_error";
    let base = workspace(family, None, family);
    let result = run_without_path(&base, &["--json"]);
    assert_eq!(result.code, Some(1), "{}", result.stderr);
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let findings = report["diagnostics"].as_array().unwrap();
    let expected = [
        ("src/lib.rs", 2, "bad::discard"),
        ("go_case/failure.go", 6, "Bad::discard"),
        ("sample_python/failure.py", 4, "bad::handler"),
        ("web/failure.ts", 2, "bad::handler"),
    ];
    assert_eq!(findings.len(), expected.len(), "{findings:#?}");
    for (file, line, subject) in expected {
        assert!(
            findings.iter().any(|d| d["lint"] == "swallowed-error"
                && d["file"] == file
                && d["line"] == line
                && d["key"] == format!("{file}::{subject}")),
            "{findings:#?}"
        );
    }

    let result = run(&base, &["sample_rust"]);
    assert_eq!(result.code, Some(1));
    assert_eq!(result.stdout.matches("error[swallowed-error]").count(), 1);

    let result = run(&base, &["--sarif"]);
    assert_eq!(result.code, Some(1));
    let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    assert_eq!(
        report["runs"][0]["tool"]["driver"]["rules"][7]["id"],
        "swallowed-error"
    );
    assert!(
        report["runs"][0]["results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|d| d["ruleId"] == "swallowed-error" && d["ruleIndex"] == 7)
    );

    assert_eq!(variant_keys(family, Some("shifted")), keys(&base));
    assert!(variant_keys(family, Some("fixed")).is_empty());
}

#[test]
fn go_fmt_fprint_to_a_writer_or_stderr_is_not_a_swallowed_error() {
    let found = lint_findings("swallowed_error_cases", "go_fprint", "swallowed-error");
    assert_eq!(found, (Some(0), Vec::new()));
}

#[test]
fn narrow_python_not_found_suppression_is_not_a_swallowed_error() {
    let found = lint_findings(
        "swallowed_error_cases",
        "python_not_found",
        "swallowed-error",
    );
    assert_eq!(found, (Some(0), Vec::new()));
}

#[test]
fn a_same_named_function_in_another_rust_module_is_not_a_fallible_call() {
    let found = lint_findings(
        "swallowed_error_cases",
        "rust_shadowed_name",
        "swallowed-error",
    );
    assert_eq!(found, (Some(0), Vec::new()));
}

#[test]
fn discarded_method_results_are_swallowed_errors() {
    let cases = [
        (
            "rust_method_discard",
            vec![
                finding("src/lib.rs", 11, "Store::close::discard"),
                finding("src/lib.rs", 15, "Store::flush::discard"),
            ],
        ),
        (
            "go_method_discard",
            vec![finding("go_case/store.go", 10, "Close::discard")],
        ),
    ];
    for (variant, expected) in cases {
        let found = lint_findings("swallowed_error_cases", variant, "swallowed-error");
        assert_eq!(found, (Some(1), expected), "{variant}");
    }
}

#[test]
fn log_only_handlers_through_a_logger_imported_macro_or_print_are_swallowed_errors() {
    let found = lint_findings("swallowed_error_cases", "log_only", "swallowed-error");
    let mut expected = vec![
        finding("src/lib.rs", 5, "cleanup::handler"),
        finding("go_case/parse.go", 10, "Check::handler"),
        finding("sample_python/parse.py", 9, "check::handler"),
    ];
    expected.sort();
    assert_eq!(found, (Some(1), expected));
}

#[test]
fn a_catch_given_a_logger_reference_is_a_swallowed_error() {
    let found = lint_findings(
        "swallowed_error_cases",
        "catch_logger_reference",
        "swallowed-error",
    );
    assert_eq!(
        found,
        (Some(1), vec![finding("web/save.ts", 2, "save::handler")])
    );
}

#[test]
fn a_go_error_branch_returning_a_nil_error_is_a_swallowed_error() {
    let found = lint_findings("swallowed_error_cases", "go_nil_error", "swallowed-error");
    assert_eq!(
        found,
        (
            Some(1),
            vec![finding("go_case/check.go", 7, "Check::handler")]
        )
    );
}

#[test]
fn thin_wrapper_reports_its_declaration_until_fixed() {
    for (variant, line) in [
        (None, Some(1)),
        (Some("unrelated"), Some(2)),
        (Some("substantive"), None),
    ] {
        let directory = workspace("thin_wrapper", variant, "thin_wrapper");
        let rule = "thin-wrapper";
        let result = run_without_path(&directory, &["--json", "thin_wrapper_fixture"]);
        assert!(matches!(result.code, Some(0 | 1)), "{}", result.stderr);
        let report: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
        let diagnostics: Vec<_> = report["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|diagnostic| diagnostic["lint"] == rule)
            .collect();
        assert_eq!(diagnostics.len(), usize::from(line.is_some()));
        if let Some(line) = line {
            assert_eq!(diagnostics[0]["key"], "thin_wrapper_fixture::Panel");
            assert_eq!(diagnostics[0]["file"], "src/lib.rs");
            assert_eq!(diagnostics[0]["line"], line);
        }
    }
}

#[test]
fn methods_that_implement_an_interface_are_not_counted_as_thin() {
    let wrong = unexpected_keys(
        "wrapper_shapes",
        WRAPPER,
        &[("typescript_implements", &[]), ("python_abc_subclass", &[])],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn static_factories_count_as_constructors_not_methods() {
    let wrong = unexpected_keys(
        "wrapper_shapes",
        WRAPPER,
        &[
            ("typescript_static_factory", &[]),
            ("python_classmethod_factory", &[]),
        ],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn rust_integration_test_helpers_are_test_code_and_not_thin_wrappers() {
    let wrong = unexpected_keys(
        "wrapper_shapes",
        WRAPPER,
        &[("integration_test_helper", &[])],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn facades_forwarding_to_standard_collections_are_thin() {
    let wrong = unexpected_keys(
        "wrapper_shapes",
        WRAPPER,
        &[
            ("rust_hashmap_facade", &["wrapper_shapes::Registry"]),
            (
                "typescript_map_facade",
                &["wrapper-shapes/web/registry::Registry"],
            ),
        ],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn javascript_and_typescript_fields_are_seen_however_they_are_declared() {
    let wrong = unexpected_keys(
        "wrapper_shapes",
        WRAPPER,
        &[
            (
                "javascript_constructor_fields",
                &["wrapper-shapes/web/account::Account"],
            ),
            (
                "typescript_mutable_field",
                &["wrapper-shapes/web/facade::Facade"],
            ),
            (
                "typescript_arrow_properties",
                &["wrapper-shapes/web/account::Account"],
            ),
        ],
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn clock_and_thin_wrapper_coexist_in_cli_and_sarif() {
    let workspace = workspace("thin_wrapper", None, "clock-and-thin-wrapper");
    write(
        &workspace,
        "tests/clock.rs",
        "#[test]\nfn waits() { std::thread::sleep(std::time::Duration::from_millis(1)); }\n",
    );
    let help = run(&workspace, &["--help"]);
    for lint in ["time-in-test", "thin-wrapper"] {
        assert!(help.stdout.contains(lint));
    }
    let result = run(&workspace, &["--sarif"]);
    assert_eq!(result.code, Some(1), "{}", result.stderr);
    let json: serde_json::Value = serde_json::from_str(&result.stdout).unwrap();
    let rules = json["runs"][0]["tool"]["driver"]["rules"]
        .as_array()
        .unwrap();
    let results = json["runs"][0]["results"].as_array().unwrap();
    for lint in ["time-in-test", "thin-wrapper"] {
        assert!(rules.iter().any(|rule| rule["id"] == lint));
        assert!(results.iter().any(|result| result["ruleId"] == lint));
    }
    let allow = workspace.join("both.allow");
    let allow = allow.to_str().unwrap();
    assert_eq!(run(&workspace, &["--update-allow", allow]).code, Some(0));
    assert_eq!(run(&workspace, &["--allow", allow]).code, Some(0));
}

#[test]
fn tramp_data_reports_a_stable_scoped_diagnostic() {
    let fixture = "tramp_data";
    let base = workspace(fixture, None, "tramp-data-base");
    let key = "tramp_data::draft#options";
    let reported = run_without_path(&base, &[fixture, "--json"]);
    assert_eq!(reported.code, Some(1), "{}", reported.stderr);
    let json: serde_json::Value = serde_json::from_str(&reported.stdout).unwrap();
    assert_eq!(json["count"], 1);
    let finding = &json["diagnostics"][0];
    assert_eq!(finding["lint"], "tramp-data");
    assert_eq!(finding["key"], key);
    assert_eq!(finding["file"], "src/lib.rs");
    assert_eq!(finding["line"], 1);
    assert!(
        finding["notes"][0]
            .as_str()
            .unwrap()
            .contains("param=options")
    );

    let text = run(&base, &[]);
    assert_eq!(text.code, Some(1));
    assert!(text.stdout.contains("tramp-data"));

    let sarif = run(&base, &["--sarif"]);
    let json: serde_json::Value = serde_json::from_str(&sarif.stdout).unwrap();
    assert_eq!(json["runs"][0]["results"][0]["ruleId"], "tramp-data");

    let unrelated = workspace(fixture, Some("unrelated"), "tramp-data-unrelated");
    assert_eq!(keys(&unrelated), [format!("tramp-data {key}")]);

    let fixed = workspace(fixture, Some("fix"), "tramp-data-fix");
    assert!(keys(&fixed).is_empty());
}

fn assert_tramp_keys(cases: &[(&str, &str, &[&str])]) {
    for &(family, variant, expected) in cases {
        let test = format!("{family}-{variant}");
        let keys = lint_keys(&workspace(family, Some(variant), &test), "tramp-data");
        assert_eq!(keys, expected, "{family}/{variant}");
    }
}

#[test]
fn tramp_data_on_two_generic_impls_gets_distinct_stable_keys() {
    let family = "tramp_data_rust";
    let both = workspace(family, Some("two_generic_impls"), "td-two-generic-impls");
    let first = run_without_path(&both, &["--json"]);
    assert_eq!(first.code, Some(1), "{}", first.stderr);
    for _ in 0..8 {
        let again = run_without_path(&both, &["--json"]);
        assert_eq!(
            again.stdout, first.stdout,
            "the report changed between runs"
        );
    }
    let json: serde_json::Value = serde_json::from_str(&first.stdout).unwrap();
    let keys: std::collections::BTreeSet<&str> = json["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["lint"] == "tramp-data")
        .map(|finding| finding["key"].as_str().unwrap())
        .collect();
    assert_eq!(
        keys.len(),
        2,
        "each impl's chain needs its own key: {keys:?}"
    );

    // The base has only the `Foo<u8>` chain; allowing it must not allow `Foo<u16>`'s.
    let base = workspace(family, None, "td-two-generic-impls-base");
    let allow = base.with_extension("allow");
    let allow = allow.to_str().unwrap();
    assert_eq!(run(&base, &["--update-allow", allow]).code, Some(0));
    let allowed = run(&both, &["--allow", allow]);
    assert_eq!(
        allowed.code,
        Some(1),
        "the new Foo<u16> chain was hidden by the Foo<u8> entry"
    );
}

#[test]
fn python_classmethod_arguments_bind_after_cls() {
    assert_tramp_keys(&[(
        "tramp_data_python",
        "classmethod_middle",
        &["app.main::a#cfg", "app.main::a#extra"],
    )]);

    let tail = workspace(
        "tramp_data_python",
        Some("classmethod_tail"),
        "tramp_data_python-classmethod_tail",
    );
    let reported = run_without_path(&tail, &["--json"]);
    let json: serde_json::Value = serde_json::from_str(&reported.stdout).unwrap();
    let finding = &json["diagnostics"][0];
    assert_eq!(finding["key"], "app.main::a#cfg");
    let last = finding["notes"].as_array().unwrap().last().unwrap();
    assert!(
        last.as_str()
            .unwrap()
            .ends_with("app.main::Svc::build param=cfg"),
        "{last}"
    );
}

#[test]
fn a_parameter_read_by_a_format_string_is_not_tramp_data() {
    assert_tramp_keys(&[(
        "tramp_data_rust",
        "format_argument",
        &["tramp_data_rust::draft#pages"],
    )]);
}

#[test]
fn a_parameter_carried_into_a_cycle_is_tramp_data() {
    assert_tramp_keys(&[(
        "tramp_data_rust",
        "cycle_fed",
        &["tramp_data_rust::start#cfg", "tramp_data_rust::start#n"],
    )]);
}

#[test]
fn a_nested_parameter_with_the_same_name_is_not_a_read() {
    assert_tramp_keys(&[
        (
            "tramp_data_rust",
            "closure_shadow",
            &["tramp_data_rust::draft#cfg"],
        ),
        (
            "tramp_data_python",
            "nested_def_shadow",
            &["app.main::a#cfg"],
        ),
    ]);
}

#[test]
fn a_parameter_passed_by_reference_is_still_passed_unchanged() {
    assert_tramp_keys(&[(
        "tramp_data_rust",
        "borrowed",
        &["tramp_data_rust::draft#ctx"],
    )]);
}

#[test]
fn a_destructured_final_parameter_still_ends_the_chain() {
    assert_tramp_keys(&[(
        "tramp_data_typescript",
        "destructured_tail",
        &["web/src/main::a#cfg"],
    )]);
}

#[test]
fn a_parameter_forwarded_to_either_of_two_callees_is_tramp_data() {
    assert_tramp_keys(&[(
        "tramp_data_rust",
        "two_callees",
        &["tramp_data_rust::draft#cfg"],
    )]);
}

#[test]
fn the_repository_passes_its_own_check() {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"));
    let reported = run(repository, &["--json"]);
    assert_eq!(reported.code, Some(0), "{}", reported.stdout);
}

const CONTRACT: &str = "speculative-abstraction";
const WRAPPER: &str = "thin-wrapper";
