# imaji-tirta

**Irrigation canal hydraulics in Rust, following the Indonesian Kriteria
Perencanaan KP-01 to KP-07.**

A library for the calculations behind an irrigation scheme: Manning and normal
depth, canal sections with every design check, the water requirement from the
field to the intake, weirs, gates, straight drops, culverts and siphons. Every
quantity is a unit type, every result carries the checks behind it, and every
function names the KP part it follows. It uses only the Rust standard library.

[![CI](https://github.com/saimskywalker/imaji-tirta/actions/workflows/ci.yml/badge.svg)](https://github.com/saimskywalker/imaji-tirta/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/rust-%E2%89%A5%201.75-orange?logo=rust)](https://www.rust-lang.org/tools/install)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/saimskywalker/imaji-tirta/blob/main/LICENSE-MIT)
![dependencies: none](https://img.shields.io/badge/dependencies-none-success)
![I/O: none](https://img.shields.io/badge/I%2FO-none-success)
![status: incubating](https://img.shields.io/badge/status-incubating-yellow)
![crates.io: not yet](https://img.shields.io/badge/crates.io-not%20yet%20published-lightgrey)

**Status:** in incubation, as a library. New KP calculations are welcome, one
procedure per issue with a worked example as its test; critical depth
([#1](https://github.com/saimskywalker/imaji-tirta/issues/1)) and tractive
force ([#2](https://github.com/saimskywalker/imaji-tirta/issues/2)) are next.
The browser calculator (the
[`web`](https://github.com/saimskywalker/imaji-tirta/issues?q=is%3Aopen+label%3Aweb)
issues) is on hold.

[Install](#install) · [What it covers](#what-it-covers) · [Usage](#usage) · [Your data](#your-data) · [Upgrading to 0.2](#upgrading-to-02) · [Contributing](#contributing)

## Install

Needs Rust 1.75 or newer. The crate is not on crates.io yet
([#3](https://github.com/saimskywalker/imaji-tirta/issues/3)), so depend on
it from git, pinned to a commit you have checked:

```toml
[dependencies]
imaji-tirta = { git = "https://github.com/saimskywalker/imaji-tirta", rev = "<commit>" }
```

## What it covers

The crate implements the equations and procedures and cites the KP part each
one comes from. It does not copy the text of the criteria or their design
tables. A value the engineer reads off a KP table or chart (freeboard against
discharge, side slope against soil, permissible velocity against bed
material) is a parameter or a table you pass in. A few types have a `Default`
with representative values so the examples run; each is documented as a
convenience to check against the current KP edition.

![available](https://img.shields.io/badge/-available-2da44e) in the crate ·
![wanted](https://img.shields.io/badge/-wanted-008672) open for a contributor

| Area | Module | KP part | Status |
|---|---|---|:---:|
| Manning's equation both ways, normal depth, Froude number, flow regime, velocity limits | `uniform_flow` | KP-03 | ![available](https://img.shields.io/badge/-available-2da44e) |
| Trapezoidal, rectangular and triangular section geometry | `section` | KP-03 | ![available](https://img.shields.io/badge/-available-2da44e) |
| Freeboard as a caller-supplied table or function | `freeboard` | KP-03 | ![available](https://img.shields.io/badge/-available-2da44e) |
| Most efficient trapezoid, full canal design routine with all checks | `design` | KP-03 | ![available](https://img.shields.io/badge/-available-2da44e) |
| Net field requirement, land preparation, efficiency chain to the intake, short supply | `water` | KP-01 | ![available](https://img.shields.io/badge/-available-2da44e) |
| Tertiary and quaternary block sizing and layout limits | `tertiary` | KP-01, KP-07 | ![available](https://img.shields.io/badge/-available-2da44e) |
| Weir, orifice and gate discharge, measuring weirs, hydraulic jump, straight drop | `structures` | KP-02, KP-04 | ![available](https://img.shields.io/badge/-available-2da44e) |
| Culvert and siphon head loss and barrel sizing | `conduit` | KP-04 | ![available](https://img.shields.io/badge/-available-2da44e) |
| Critical depth for trapezoidal, rectangular and triangular sections ([#1](https://github.com/saimskywalker/imaji-tirta/issues/1)) | | | ![wanted](https://img.shields.io/badge/-wanted-008672) |
| Mean boundary shear (tractive force) against a permissible value ([#2](https://github.com/saimskywalker/imaji-tirta/issues/2)) | | | ![wanted](https://img.shields.io/badge/-wanted-008672) |

### Units

SI throughout, with the two exceptions Indonesian irrigation practice insists
on: depth rates in mm/day and areas in hectares. Every quantity is its own
type, so the compiler rejects a discharge passed where a depth rate is wanted.

| Quantity | Type | Unit |
|---|---|---|
| Length, depth, width, head, freeboard | `Length` | m |
| Flow area, cross section area | `Area` | m² |
| Velocity | `Velocity` | m/s |
| Discharge | `Discharge` | m³/s |
| Bed slope, energy slope | `Slope` | m/m |
| Side slope | `SideSlope` | m horizontal per 1 m vertical |
| Manning roughness | `ManningN` | s·m^(-1/3) |
| Dimensionless ratio, efficiency, coefficient | `Ratio` | none |
| Evapotranspiration, percolation, rainfall | `DepthRate` | mm/day |
| Standing water layer | `WaterLayer` | mm |
| Irrigated area | `Hectares` | ha |
| Period | `Days` | day |

Litres per second, m³/s and mm/day get mixed freely in irrigation work, and a
silent mix-up is the classic way to get the answer wrong. Conversions are
named methods (`Discharge::from_litres_per_second`, `DepthRate::over_area`,
`Discharge::as_depth_rate_over`), and the mm/day to l/s/ha divisor 8.64
appears in one place in the code. Every constructor rejects `NaN`, infinity
and, where the quantity cannot be negative, a negative value.

## Usage

Size a secondary canal for 1.85 m³/s on a slope of 1 in 2500, with a bed
width twice the depth:

```rust
use imaji_tirta::design::{design_channel, ChannelDesignInput, SectionProportion};
use imaji_tirta::freeboard::FreeboardTable;
use imaji_tirta::uniform_flow::{NormalDepthOptions, VelocityLimits};
use imaji_tirta::units::{Discharge, ManningN, SideSlope, Slope};

fn main() -> Result<(), imaji_tirta::KpError> {
    let freeboard = FreeboardTable::default();
    let design = design_channel(&ChannelDesignInput {
        design_discharge: Discharge::new(1.85)?,
        bed_slope: Slope::one_in(2500.0)?,
        side_slope: SideSlope::new(1.5)?,
        roughness: ManningN::new(0.025)?,
        proportion: SectionProportion::BedWidthDepthRatio(2.0),
        velocity_limits: VelocityLimits::from_range(0.25, 0.70)?,
        freeboard_rule: &freeboard,
        max_froude: Some(0.7),
        min_freeboard: None,
        solver: NormalDepthOptions::default(),
    })?;

    assert!(design.all_checks_pass());
    println!("{design}");
    Ok(())
}
```

It prints:

```text
Trapezoidal canal section, KP-03 uniform flow design
  design discharge Q           1.8500 m³/s
  bed slope S                0.000400 m/m
  side slope m                  1.500 h:1v
  roughness n                  0.0250 s/m^(1/3)
  bed width b                   1.926 m
  flow depth h                  0.963 m
  b/h ratio                     2.000
  flow area A                   3.246 m²
  wetted perimeter P            5.398 m
  hydraulic radius R            0.601 m
  top width T                   4.815 m
  hydraulic depth D = A/T       0.674 m
  mean velocity V               0.570 m/s
  Froude number Fr              0.222  subcritical
  freeboard F                   0.600 m
  total depth h + F             1.563 m
  width at bank level           6.615 m
  computed discharge           1.8500 m³/s
  solver iterations                 0
Checks
  minimum velocity                  0.570 m/s      limit    0.250  PASS        minimum velocity against sedimentation, KP-03 for canals and KP-04 for closed conduits, limit supplied by the caller
  maximum velocity                  0.570 m/s      limit    0.700  PASS        maximum permissible velocity for the bed, lining or barrel material, KP-03 for canals and KP-04 for closed conduits, limit supplied by the caller
  Froude number                     0.222          limit    0.700  PASS        KP-03 canal flow to stay well below critical, limit supplied by the caller
  flow regime                       0.222                          PASS        uniform flow is subcritical, a conveyance canal must be subcritical
  freeboard                         0.600 m                        NOT CHECKED project minimum freeboard over and above the freeboard rule
  discharge reproduction            0.000                          PASS        sized section put back through Manning must return the design discharge to within 1e-4 relative
Overall: all checks pass
```

The 0.60 m freeboard comes from `FreeboardTable::default()`, a convenience
table. For a real design, build a `FreeboardTable` from the current KP-03
edition.

How it behaves:

- **No panics.** Every fallible call returns a `KpError` that names the bad
  parameter.
- **Bounded solvers.** Normal depth and barrel sizing bisect within a stated
  tolerance and iteration limit, and return `DidNotConverge` or `NoBracket`
  instead of an unconverged answer.
- **A failed check does not stop the calculation.** The result comes back with
  the failure recorded, so you can see by how much a limit is exceeded.

Three examples print full reports:

```text
cargo run --example trapezoidal_channel   # one canal sized three ways
cargo run --example intake_requirement    # field to intake, tertiary layout, short supply
cargo run --example drop_and_siphon       # drop basin and siphon barrel
```

## Your data

imaji-tirta is arithmetic on the numbers you pass in. It reads no files,
opens no network connections, reads no environment variables, prints nothing
and has no dependencies. `tests/architecture.rs` fails the build if code in
`src/` starts doing any of that, or adds a dependency.

## Upgrading to 0.2

Module paths, functions, types and fields are unchanged. Two functions now
reject input they used to accept:

- `water::diversion_requirement` returns an error if an efficiency in the
  `EfficiencyChain` is 0 or above 1, also when the chain was built field by
  field rather than with `EfficiencyChain::new`.
- `water::assess_short_supply` returns an error if a `RotationCriteria`
  threshold is not between 0 and 1, or is above the threshold before it.

Details in the
[CHANGELOG](https://github.com/saimskywalker/imaji-tirta/blob/main/CHANGELOG.md).

## Terms

Indonesian terms are used where they are the accepted name, with an English
gloss on first use: petak tersier (tertiary block), petak kuarter (quaternary
block), saluran primer (primary canal), saluran sekunder (secondary canal),
saluran tersier (tertiary channel), bangunan bagi (division structure),
bangunan sadap (offtake structure), bangunan terjun (drop structure), tinggi
jagaan (freeboard), golongan (rotation group).

## Why this exists

Engineering calculation in Indonesia largely runs on spreadsheets passed
between offices by email, with no version control, no tests and no way to
tell whether the copy you were sent still matches the one that was checked.
In a library with a test suite the arithmetic can be reviewed, the
assumptions are written down, and a change that breaks a result fails loudly.
For steel and concrete members, load combinations and seismic base shear, see
[imaji-structural-sni](https://github.com/saimskywalker/imaji-structural-sni).

Everything here is a calculation aid. It is not a substitute for a licensed
engineer's judgement, and no result from it should be built without being
checked against the governing criteria and the conditions of the site.

## Contributing

Contributions are welcome, from a hand-calculated test to a new KP procedure.
The issues below say which files to touch and how to tell you are done.

[![good first issue](https://img.shields.io/github/issues/saimskywalker/imaji-tirta/good%20first%20issue?label=good%20first%20issue&color=7057ff)](https://github.com/saimskywalker/imaji-tirta/issues?q=is%3Aopen+label%3A%22good+first+issue%22+label%3Aaccepted)
[![help wanted](https://img.shields.io/github/issues/saimskywalker/imaji-tirta/help%20wanted?label=help%20wanted&color=008672)](https://github.com/saimskywalker/imaji-tirta/issues?q=is%3Aopen+label%3A%22help+wanted%22+label%3Aaccepted)
[![documentation](https://img.shields.io/github/issues/saimskywalker/imaji-tirta/documentation?label=documentation&color=0075ca)](https://github.com/saimskywalker/imaji-tirta/issues?q=is%3Aopen+label%3Adocumentation+label%3Aaccepted)

### Pick something

| Label | What it means |
|---|---|
| `good first issue` | Small and self-contained, such as a test that pins an example's numbers with a hand calculation. |
| `help wanted` | A new KP procedure. Needs a worked example from a source you can name. |
| `documentation` | Docs and examples. |
| `accepted` | Ready to work on. Only issues with this label can be closed by a pull request. |
| `web` | The browser calculator. On hold: please do not start on these. |

Comment on the issue before you start, so two people do not do the same work.
No issue fits? Open a feature request for the KP procedure you need, with the
KP part and a worked example from a book or document you can cite.

### Make the change

```bash
git clone https://github.com/<you>/imaji-tirta && cd imaji-tirta
cargo run --example trapezoidal_channel                        # see it work
cargo fmt --all -- --check && cargo clippy --locked --all-targets -- -D warnings
cargo test --locked && cargo doc --no-deps                     # before a PR
```

### What a pull request needs

The `PR rules` check enforces the first four:

- **`Closes #N`** pointing at an `accepted` issue, and one issue per pull
  request.
- **A test** for every change under `src/`: a new `#[test]` or a change under
  `tests/`. A bug fix comes with a test that fails without it.
- **At most 400 changed lines** (`Cargo.lock` not counted), and no
  `#[allow(`, `#[expect(` or `#[rustfmt::skip]`.
- **At most 2 open pull requests** per person.
- **Sources, not memory.** A new calculation names its KP part in the doc
  comment and is tested against a worked example whose document, edition and
  page are in a comment. No text or design tables copied from the KP
  documents.
- **AI use is fine.** Say which tool and model in the template's "AI use"
  section, write the description yourself, and make sure you understand every
  line you submit.

[CONTRIBUTING.md](https://github.com/saimskywalker/imaji-tirta/blob/main/CONTRIBUTING.md)
has the details, and
[AGENTS.md](https://github.com/saimskywalker/imaji-tirta/blob/main/AGENTS.md)
is the brief to give a coding agent.

### What you can expect

A reply on new issues and pull requests within 3 days, and a review within 7
days of the checks going green. If that slips, a comment pinging the
maintainer is welcome.

Please follow the
[code of conduct](https://github.com/saimskywalker/imaji-tirta/blob/main/CODE_OF_CONDUCT.md).

## Licence

MIT © saimskywalker. See
[LICENSE-MIT](https://github.com/saimskywalker/imaji-tirta/blob/main/LICENSE-MIT).
