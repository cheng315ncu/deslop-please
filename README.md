# deslop-please

[![slop](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fdeterministic-machines%2Fdeslop-please%2Fbadges%2Fslop.json)](https://github.com/deterministic-machines/deslop-please/actions/workflows/ci.yml?query=branch%3Amain)
[![test](https://github.com/deterministic-machines/deslop-please/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/deterministic-machines/deslop-please/actions/workflows/ci.yml?query=branch%3Amain)
[![crates.io](https://img.shields.io/crates/v/deslop-please.svg)](https://crates.io/crates/deslop-please)

An opinionated linter to remove sloppy code. It follows [*A Philosophy of Software Design*](https://www.amazon.com/Philosophy-Software-Design-John-Ousterhout/dp/1732102201): 
**deep** modules, **narrow** interfaces. 


```bash
cargo install deslop-please
```

Supports Rust, TypeScript, JavaScript, Go and Python. More languages are welcome as long as they have a [`tree-sitter`](https://tree-sitter.github.io/tree-sitter/) grammar.

```bash
> deslop-please

error[field-leak]: `RunQueue::items` is known outside `RunQueue`: 4 places in 2 modules
  --> src/sched/policy.rs:7:1
  = note: src/sched/policy.rs:7:1: `runqueue::sched::policy::admit`
  = note: src/sched/policy.rs:12:1: `runqueue::sched::policy::next`
  = note: src/sched/report.rs:4:1: `runqueue::sched::report::backlog`
  = note: src/sched/report.rs:8:1: `runqueue::sched::report::drained`
    runqueue::queue::ring::RunQueue
      items ◀━┳━ 2  runqueue::sched::policy
              ┗━ 2  runqueue::sched::report
      also known outside: head
      kept: limit

deslop-please: 65535 errors, well done!
```

Pass `--lang` to check one language (`rust`, `typescript`/`ts`/`js`, `go`, `python`/`py`):

```bash
deslop-please --lang ts
```

### It's not my fault 

Sure, let's just mute them:

```bash
deslop-please --update-allow .deslop-please.allow  
deslop-please --allow .deslop-please.allow 
```

### Add to your `AGENTS.md`

```markdown
-  Run [`deslop-please`](https://github.com/deterministic-machines/deslop-please) to check for sloppy code structure.
-  Errors flagged by `deslop-please` must be fixed from first principles, don't do mechanical moves to hide them.
    - `module-cycle` & `tangle`: what is the indented layer of abstraction? Which module should be at which layer?
    - `field-leak` & `shallow-module`: Why we have these fields/functions at all? What are the patterns of use? Can they be hidden behind a narrow interface? Don't fix each leak one at a time, fix them holistically.
    - Draw a diagram to help user understand the before and proposed after structure.
```

## Why they are sloppy 

They are really just one single idea: **deep** modules, **narrow** interfaces.

Deep modules hide the details from you and your agents, so you only need to care about the narrow interface.

### module-cycle

![module-cycle: before, modules kinds and socket use each other, though listen, Stream::new and BACKLOG_MOST only form a chain; after, BACKLOG_MOST moves into kinds and only socket uses kinds](docs/module-cycle.svg)


### tangle

![tangle: before, Tasks in kernel and Timers in its child module timers know each other, with no module cycle; after, tick in kernel calls both and Timers no longer knows Tasks](docs/tangle.svg)

### field-leak

![field-leak: before, functions in sched push to, index and bump the items and head of RunQueue; after, they call push, pop and backlog, and only RunQueue works on its fields](docs/field-leak.svg)

### shallow-module


![shallow-module: before, app calls 9 of the 15 functions of store; after, it calls new, load and summary, and the rest are hidden behind them](docs/shallow-module.svg)

## Proposed structural lints

The following 12 lints are proposals for future releases. The [proposal plan](https://github.com/cheng315ncu/deslop-please/blob/slop-corpus/plan.md) describes what each rule would report and which cases it would leave alone.

![pass-through-chain. Before, run calls dispatch, which forwards to parse. After, run calls parse directly.](docs/lint-overview/pass-through-chain.svg)

<details>
<summary>More examples of calls and parameters</summary>

![thin-wrapper. Most public methods just forward calls or return fields. This example uses the underlying Map directly.](docs/lint-overview/thin-wrapper.svg)
![tramp-data. The same argument passes untouched through several calls. Pass it directly to the function that uses it.](docs/lint-overview/tramp-data.svg)
![boolean-trap. A long parameter list or several positional booleans make a call hard to read. An options object gives each flag a name.](docs/lint-overview/boolean-trap.svg)

</details>

<details>
<summary>Modules and abstractions</summary>

![junk-drawer. One module exposes several unrelated helpers. Group the helpers into modules with clear responsibilities.](docs/lint-overview/junk-drawer.svg)
![feature-envy. A function works mostly with another type or module. Move the behavior to the code that owns the data.](docs/lint-overview/feature-envy.svg)
![speculative-abstraction. An internal contract has zero or one implementation. In this example, the caller can use DiskStorage directly.](docs/lint-overview/speculative-abstraction.svg)
![structural-clone. Functions in different files have the same normalized body. Extract the shared logic into one function.](docs/lint-overview/structural-clone.svg)

</details>

<details>
<summary>Errors, comments, and tests</summary>

![swallowed-error. An error is discarded or merely logged. Let the original error reach the caller.](docs/lint-overview/swallowed-error.svg)
![silent-fallback. A broad error handler returns a default value. Propagate the failure and preserve its cause.](docs/lint-overview/silent-fallback.svg)
![parrot-comment. A comment restates the next line of code. Explain the constraint behind that line.](docs/lint-overview/parrot-comment.svg)
![hollow-test. A test can pass without exercising production behavior. Assert the result of the production code.](docs/lint-overview/hollow-test.svg)

</details>

### Corpus verification

The [test corpus](https://github.com/cheng315ncu/deslop-please/blob/slop-corpus/tests/fixtures/slop_corpus/README.md) includes runnable examples in Rust, Go, Python, TypeScript, and JavaScript. Its `expect:` markers identify intended findings, and its `clean:` markers identify cases that should pass. The marker verifier compares those annotations with a candidate's JSON output and lists misses, false positives, and unmarked findings.

![The marker verifier compares annotated test cases from all four language frontends with JSON diagnostics.](docs/lint-overview/verification.svg)

## License

MIT
