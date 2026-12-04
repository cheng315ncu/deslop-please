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

The following 12 lints are proposals for future releases. The [proposal plan](plan.md) describes what each rule would report and which cases it would leave alone.

![pass-through-chain: before, run calls dispatch, which only forwards to parse; after, run calls parse directly](docs/lint-overview/pass-through-chain.svg)

<details>
<summary>More examples of calls and parameters</summary>

![thin-wrapper: before, get, set, has and clear of Cache only forward to the same methods of Map; after, app creates a Map and calls it directly](docs/lint-overview/thin-wrapper.svg)
![tramp-data: before, trace_id passes untouched through decode and route on its way to send; after, handle passes trace_id to send directly](docs/lint-overview/tramp-data.svg)
![boolean-trap: before, main calls render with three positional booleans; after, it passes an options object that names cache, trace and pretty](docs/lint-overview/boolean-trap.svg)

</details>

<details>
<summary>Modules and abstractions</summary>

![junk-drawer: before, utils holds nine unrelated helpers; after, they are grouped into io, render, crypto and jobs](docs/lint-overview/junk-drawer.svg)
![feature-envy: before, total in pricing reads the items, tax, shipping and discount of Order; after, total moves into Order and checkout calls it](docs/lint-overview/feature-envy.svg)
![speculative-abstraction: before, report calls the Storage interface, whose only implementation is DiskStorage; after, report calls DiskStorage directly](docs/lint-overview/speculative-abstraction.svg)
![structural-clone: before, normalize_rows in csv.py and normalize_items in tsv.py have the same body; after, both files call normalize in rows.py](docs/lint-overview/structural-clone.svg)

</details>

<details>
<summary>Errors, comments, and tests</summary>

![swallowed-error: before, load catches every error from read and only logs it; after, load returns what read returns and the error reaches main](docs/lint-overview/swallowed-error.svg)
![silent-fallback: before, rows returns an empty list when reading fails; after, it raises ReadError from the original OSError](docs/lint-overview/silent-fallback.svg)
![parrot-comment: before, the comment above queue.append restates it; after, the comment says replay must preserve arrival order](docs/lint-overview/parrot-comment.svg)
![hollow-test: before, test_port asserts True and never calls parse_port; after, it asserts that parse_port returns 443](docs/lint-overview/hollow-test.svg)

</details>

### Corpus verification

The [test corpus](tests/fixtures/slop_corpus/README.md) includes runnable examples in Rust, Go, Python, TypeScript, and JavaScript. Its `expect:` markers identify intended findings, and its `clean:` markers identify cases that should pass. The marker verifier compares those annotations with a candidate's JSON output and lists misses, false positives, and unmarked findings.

![verification: the marker verifier compares the expect and clean markers of the test corpus with the JSON diagnostics of deslop-please and reports misses, false positives and unmarked findings](docs/lint-overview/verification.svg)

## License

MIT
