# deslop-please

[![slop](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fdeterministic-machines%2Fdeslop-please%2Fbadges%2Fslop.json)](https://github.com/deterministic-machines/deslop-please/actions/workflows/ci.yml?query=branch%3Amain)
[![test](https://github.com/deterministic-machines/deslop-please/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/deterministic-machines/deslop-please/actions/workflows/ci.yml?query=branch%3Amain)
[![crates.io](https://img.shields.io/crates/v/deslop-please.svg)](https://crates.io/crates/deslop-please)
[![crates.io downloads](https://img.shields.io/crates/d/deslop-please?label=crates.io%20downloads)](https://crates.io/crates/deslop-please)
[![release downloads](https://img.shields.io/github/downloads/deterministic-machines/deslop-please/total?label=release%20downloads)](https://github.com/deterministic-machines/deslop-please/releases)

An opinionated linter to remove sloppy code. It follows [*A Philosophy of Software Design*](https://www.amazon.com/Philosophy-Software-Design-John-Ousterhout/dp/1732102201): 
**deep** modules, **narrow** interfaces. 


```bash
cargo install deslop-please
# or, without Rust, a prebuilt binary for Linux or Apple Silicon:
curl -fsSL https://raw.githubusercontent.com/deterministic-machines/deslop-please/main/install.sh | sh
# or with Nix:
nix run github:deterministic-machines/deslop-please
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

`junk-drawer` reports modules with at least eight disconnected groups of entities that callers use from at least two other modules. A shared type or helper can connect the entities into one group.

`speculative-abstraction` reports internal contracts such as a private trait backed by only one type. Concrete test doubles count as implementations, and public contracts are exempt.

`thin-wrapper` reports types such as a facade with four public methods, three of which simply read fields or forward calls.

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
    - `time-in-test`: what is the test waiting for? Wait for that itself, or pass the clock in and let the test set it.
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

### time-in-test

A test that sleeps or reads the clock is guessing at a timing the interface doesn't tell it.

![time-in-test: before, the test drains starts its work and sleeps 100 ms, hoping the work is done; after, it joins the thread the work runs on and waits exactly as long as the work takes](docs/time-in-test.svg)
### pass-through-chain

`quote → calculate → total` adds two forwarding calls before `total` does the work. The report names every step. A single forwarder, or a function that checks the input before it delegates, does not start a chain.

### boolean-trap

A signature with three or more positional booleans or eight or more parameters
is hard to read at the call site. Give related flags names in an options type,
for example `export(path, ExportOptions { overwrite: true, ..Default::default() })`.

### feature-envy

A function that adds together four distinct measurements from another module and uses none of its own module's items may belong with those measurements. The rule requires at least four distinct items from that target and two thirds of the function's distinct uses to point there. Repeated uses of one member count once.

### hollow-test

A test should check behavior it actually exercises. For example, calling `total(3)` and asserting `true` passes even if `total` returns the wrong value. Assert the result instead, as in `assert_eq!(total(3), 4)`. Recognized test assertions may also check a production error or a mock that production code uses.

### parrot-comment

Adjacent comments such as `// Increment retry count.` above
`retry_count += increment;` repeat what readers can already see. Use a
comment to explain why the scheduler needs that retry.

### silent-fallback

A broad error path substitutes a default and hides the failure. For example, `text.parse::<u32>().ok().unwrap_or(0)` makes invalid input indistinguishable from a valid zero. Return the parse error or handle the specific failure that makes a default appropriate.

### structural-clone

Long functions in different files that repeat the same operators, control
flow, and external references tend to drift as their copies change. A pair
of 25-line ledger calculations with renamed locals and different limits can
usually share one calculation that takes the limit as an input.

### swallowed-error

A fallible operation loses its error when it is assigned to a discard pattern, or when its handler only logs or exits. For example, `let _ = text.parse::<u32>();` discards the parse error. Return the error with `?` or handle it where you have enough context to recover.

### tramp-data

`draft(options) → arrange(settings) → layout(config) → print(config)` carries one parameter through three calls before the last function uses it. Each call must resolve to a workspace function, and the intervening functions must pass the value unchanged. Other arguments can change on the way.

## License

MIT
