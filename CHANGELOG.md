# Changelog

The crate is not on crates.io yet, and no version has been tagged. Versions
here mark the state of `main`.

## 0.2.0

Module paths, functions, types, fields and `KpError` variants are unchanged.
Results for valid input are unchanged too, except that `normal_depth` now
solves some depths it wrongly rejected. Two functions now reject input they
used to accept, which is why this is 0.2 and not 0.1.1. See "Upgrading to
0.2" in the README for the short version.

### Breaking

- `water::diversion_requirement` checks the `EfficiencyChain` it is given.
  An efficiency of 0 is a `NotPositive` error and one above 1 an
  `OutOfRange` error, naming `tertiary_efficiency`, `secondary_efficiency` or
  `primary_efficiency`. The fields are public, so a chain built field by
  field skipped the checks in `EfficiencyChain::new`: an efficiency of 1.5
  made the intake requirement smaller than the field requirement, and 0
  failed with an unclear "at_tertiary_offtake must be a finite number".
- `water::assess_short_supply` checks the `RotationCriteria`. Each threshold
  must be a number from 0 to 1, `two_groups_above` may not be above
  `continuous_above`, and `three_groups_above` may not be above
  `two_groups_above`. A `NaN` threshold used to report every supply as
  insufficient.

### Fixed

- `normal_depth` now tries `max_depth` itself as the last trial depth. It
  doubled the trial depth from 0.1 m and gave up at the first value above
  `max_depth`, so a normal depth between the last doubling and `max_depth`
  was reported as `NoBracket`: with the default 100 m limit, anything from
  51.2 m to 100 m; with `max_depth: 0.15`, anything above 0.1 m.
  `design_channel` with `SectionProportion::FixedBedWidth` uses the same
  solver.
- `normal_depth` and `size_circular_barrel` stop with `DidNotConverge` once
  the bracket is two adjacent `f64` values. With a tolerance finer than that,
  they used to run every allowed iteration: 10 million took about a second in
  a release build, and `u32::MAX` would take several minutes.

### Changed

- The source tree is layered: `src/foundation/` (units, errors, checks),
  `src/canal/` (KP-03), `src/planning/` (KP-01, KP-07), `src/works/` (KP-02,
  KP-04) and `src/report/` (the `Display` impls that print calculation
  reports). Public paths stay flat (`imaji_tirta::design`,
  `imaji_tirta::units`, ...), and the three examples print byte for byte the
  same reports as before.

### Security and privacy

- `.github/workflows/pr-rules.yml`: the lint suppression step printed file
  names and added lines from the pull request as they were, so a file named
  `::error title=Fake::x.rs` ran as a GitHub Actions workflow command. They
  are now printed between `::stop-commands::` markers, and every changed
  `clippy.toml` or `rustfmt.toml` gets its own "is changed" line.
  `tests/pr_rules.rs` checks this.
- `tests/architecture.rs` fails if code in `src/` reads files, opens a network
  connection, starts a process, reads the environment, prints, uses `unsafe`,
  `unwrap`, `expect` or `panic!`, imports from a later layer, or if a
  dependency is added. It also checks that the mm/day to l/s/ha divisor 8.64
  appears only in `units.rs`.
- The package now holds only `src/`, `examples/`, `tests/`, the README, this
  changelog and the licence. It used to include `.github/` and the
  contributor files.

### Docs

- README rewritten: status (in incubation as a library, new KP calculations
  welcome, browser calculator on hold), install, coverage table with status
  labels, real example output, "Your data", upgrade notes and a contributing
  guide. Its Rust example now runs as a doctest.
- AGENTS.md and CONTRIBUTING.md describe the layers and where new code goes.
- SECURITY.md: 0.2.x is the supported version.

## 0.1.0

The first state of the crate on `main`: KP-03 uniform flow, sections,
freeboard and canal design; KP-01 water requirement and tertiary blocks;
KP-02 and KP-04 structures, culverts and siphons.
