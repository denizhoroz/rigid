# templater-comparison

Rust template engines compared for `app/rigid-cli/src/templater.rs`. Measured 2026-12-14.

## Recommendation

Switch to **askama**. Same Jinja syntax as now, template typos fail the build, +1 KB binary instead of minijinja's +405 KB.

If staying on minijinja: set `UndefinedBehavior::Strict` in `render()`, so a misspelled variable errors instead of writing a blank field.

## Method

- One binary per engine, built with rigid-cli's release profile (`opt-level = 3`, fat LTO, `codegen-units = 1`, `panic = "abort"`, stripped).
- Each renders the 3 current templates (`docs`, `form`, `form_question`) as 4 outputs: doc, resource doc, form, question.
- All 10 outputs are byte-identical to the current minijinja output.
- Size is compared to a std-only `format!` version (136 KB), which also matched.
- Render time is the best of 5 runs, 20,000 iterations each, and includes engine setup and template parsing per call, as `templater.rs` does now.
- Clean build is one run per engine in its own target dir, so expect about ±1 s noise.

## Results

| Engine | Kind | Binary size added | Clean build | Extra deps | 4 renders | Template changes needed |
|---|---|---|---|---|---|---|
| **askama** 0.16.1 | compile-time | **+1 KB** | 7.9 s | +11 (build only) | **0.8 µs** | Same syntax; templates move to files |
| **boilerplate** 1.3.0 | compile-time | +2 KB | **5.4 s** | +11 (build only) | 1.6 µs | Rewrite in Rust syntax (`%% if self.resource {`) |
| sailfish 0.11.9 | compile-time | +2 KB | 6.2 s | +17 | 0.8 µs | Rewrite in `<% %>` syntax |
| tinytemplate 1.2.1 | runtime | +77 KB | 5.7 s | +5 | 8 µs | Rewrite; last release 2021 |
| upon 0.11.0 | runtime | +185 KB | 7.0 s | +2 | 18 µs | None |
| **minijinja** 3.1.0 (current) | runtime | +405 KB | 9.6 s | +1 | 14 µs | None |
| handlebars 6.4.4 | runtime | +425 KB | 14.9 s | +32 | 149 µs | Rewrite in `{{#if}}` syntax |
| tera 2.4.0 | runtime | +774 KB | 18.0 s | +1 | 48 µs | None |
| liquid 0.26.11 | runtime | +2,074 KB | 23.1 s | +35 | 124 µs | None; a custom filter takes about 20 lines of derive code |

All engines render in under 0.2 ms, so speed does not matter for a CLI.

## Misspelled variable

Rendering `{{ titel }}` when only `title` is set:

| Engine | Result |
|---|---|
| askama, boilerplate, sailfish | Build fails |
| tera, upon, liquid, tinytemplate | Runtime error |
| minijinja, handlebars | Renders empty, no error |

rigid-cli never sets an undefined mode for minijinja, so today a misspelled variable writes a blank field into the generated file.

## Maintenance

| Engine | Latest release | Recent downloads (90 days) |
|---|---|---|
| askama | 2026-09-04 | 21.0 M |
| handlebars | 2026-08-12 | 20.5 M |
| minijinja | 2026-11-07 | 19.8 M |
| tera | 2026-09-11 | 8.5 M |
| liquid | 2025-02-04 | 2.1 M |
| upon | 2026-07-25 | 154 K |
| sailfish | 2026-10-26 | 124 K |
| boilerplate | 2026-11-26 | 44 K |
| tinytemplate | 2021-03-04 | 88.8 M (mostly pulled in through criterion) |

## Quirks

- askama and sailfish drop one trailing newline from every template file, and no setting turns this off (`askama_derive` `input.rs`). Fix: an extra blank line at the end of each template file.
- askama 0.16 needs `#[askama::filter_fn]` on custom filters such as `yaml`.
- askama, sailfish and boilerplate cannot read a `const &str`. Templates go in a `templates/` folder or as a literal in the derive attribute. They are still compiled into the binary.
- minijinja 3 with `default-features = false` has no serde support, so values are built with `context!`, as `templater.rs` already does.

## Not tested

- Sizes inside the `rig` binary; only standalone programs were measured.
- Whether `UndefinedBehavior::Strict` is available in minijinja when default features are off.
- Mustache-style engines (ramhorns, mustache): they have no filters, so the `yaml` logic would move into Rust anyway.
- HTML-only engines (maud, markup).
