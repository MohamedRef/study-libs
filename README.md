# Study libraries

Shared Rust packages for Batna, Steps and Kabar. Each package has a focused
API. The apps own their curriculum, settings, interface and release pipeline.

| Package | Owns | App inputs |
| --- | --- | --- |
| `study-lesson-scheduler` | Fair allocation, subject rotation, per-lesson deadlines (nearest exam first, `agendas_with_deadlines`), split lessons, the synced last place (`LastPlace`) and what Today's lesson button opens (`continue_lesson`) | Ordered lessons, the minutes available on each day and the learner's last place |
| `study-review` | [crates/review](crates/review) | FSRS history preparation with product-owned review eligibility and clocks; `same_as` links (duplicate items that share one schedule, with their checks) |
| `study-update-ui` | Download progress math, accessibility and layout | Byte counts, translated labels, formatted numbers and theme accent |
| `study-update-verify` | [crates/update-verify](crates/update-verify) | Shared signature and format verification with product-owned manifest types |
| `study-shell` | [crates/shell](crates/shell) | Sheet gesture decisions, Back navigation, return points after a jump and plain-text copy for product shell adapters |
| `study-platform` | [crates/platform](crates/platform) | Document picker lifecycle and polling, and slow work off the UI thread (`off_thread`, `detach`) so buttons keep answering |
| `study-storage` | [crates/storage](crates/storage) | Read-only SQLite metadata |
| `study-testkit` | [crates/testkit](crates/testkit) | Versioned wire compatibility checks |
| `study-ui` | [crates/ui](crates/ui) | Semantic cards, navigation rows, a compact curriculum tree the return-to-where-you-were bar, the focus-mode button (on a phone it also hides the screen's marked extras), the lesson study timer (today's active minutes toward the daily goal, hideable), an answered question's explanation (why each option is right or wrong, the educational objective) and the exam-night sheet (a course's weak facts, notes, highlights, mnemonics, key facts and tables on one page, with print to paper or PDF) |
| `study-sync` | [crates/sync](crates/sync) | Sync retry backoff with product-owned limits, and the front/back script (`FOREGROUND_JS`) that pulls on return and pushes before leaving |
| `study-assessment` | [crates/assessment](crates/assessment) | Stable seed and option ordering for medical exams and exports |
| `study-sql` | [crates/sql](crates/sql) | SQLite value types, caller-owned schema steps and the Durable Object adapter |
| `study-anki` | [crates/anki](crates/anki) | Genanki-compatible note identity and SQLite collection encoding |

The optional SQL Worker adapter requires Rust 1.91 or newer. Product servers
provide schema steps, query text, account policy and any storage bindings.

The scheduler was extracted without behavior changes from the identical
implementations in the three apps. The app continues to choose its eligible
lessons, how much time to set aside for reviews, and which days have capacity.

The [Dioxus CLI action](.github/actions/dx/action.yml) provides the same cached
installer for all three app pipelines. Each calling workflow owns runner
selection, the Dioxus version, build targets and publish steps. Pin the action
to a reviewed commit alongside the Cargo dependencies.

The [apt install action](.github/actions/apt-install/action.yml) installs
Ubuntu packages (or Playwright's Chromium dependencies) through the first
Ubuntu mirror that answers, so a runner mirror outage doesn't fail a job.

The [failure alert action](.github/actions/failure-alert/action.yml) runs as
the last job (`Alert if main breaks`) of each watched app workflow: when a
deploy or scheduled check fails on main it opens one "<workflow> failed on
main" issue, and closes it when the next run passes. Running inside the
workflow, not from a separate `workflow_run` workflow, keeps the Actions list
to real runs only. Any needed job that did not pass or skip counts as a
failure, a job no runner picked up included, and so does a scheduled run that
ended cancelled. It retries GitHub API calls that come back cut off.

The [content feed action](.github/actions/content-feed/action.yml) publishes
new lessons, questions and pictures to an app's stable, beta and alpha feeds
without a release. It builds the content pack with the released app's own
tools (tag `v<version>`) from today's `content/`, carries the app files over,
and lists the lessons that changed in the feed's history, so installed apps
take it in the background. Content the released tools refuse waits for the
next release, and nothing is published while the app's release workflow runs.
The live pack is either a feed asset of platform `content` (Batna, Steps) or
the manifest's own `content` file (Kabar), and `content-paths` names every
folder the content comes from (Kabar adds `curriculum`).

The [release page action](.github/actions/release-page/action.yml) builds the
page a release is installed from by hand (`v<version>`), laid out like
RustDesk's releases: a download table with one column per platform (Android,
macOS, web) and one row per architecture, first-time install steps, then the
changelog from the feed's newest history entry. It names the files the table
links to `<App>-<version>-android-arm64.apk` and
`<App>-<version>-macos-arm64.zip`, with `SHA256SUMS.txt` beside them. The
update feeds keep their own file names, which installed apps read.

The web build (`crates/shell/web`) ships the content pack in 20 MiB parts
(`split-pack.py`, joined by `web-pack.mjs`) and fails before deploying if any
file passes 24 MiB (`check-assets.py`): Cloudflare refuses files over 25 MiB.

Consumers pin a full commit in Cargo.toml and commit Cargo.lock. Verify library
changes with Cargo checks here, then update the pin and run the affected
applications' checks. An app releases the new revision through its own pipeline.
See [adoption.md](adoption.md) for product status and rollback.

The [roadmap](roadmap.md) lists candidate packages and the evidence required before adoption.

## Theme contract

Shared stylesheets take colour from role tokens, never from a product's own
palette names, because the same name means different things across the apps
(Kabar's `--accent` is a pale container; Batna's and Steps' is the brand).
Each app sets the roles once on its root, next to its palette:

| Role | Meaning | Fallback |
| --- | --- | --- |
| `--ui-brand` | Ink and outlines for the selected or current thing (calendar days, picked options, focus) | `--accent` |
| `--ui-ok` | Done and right | `--good` |
| `--ui-bad` | A wrong answer the learner picked | `--bad` |

Kabar maps `--ui-brand` to its `--primary`; Batna and Steps keep the fallback.
A new shared rule uses a role with that fallback and never a literal colour.

## License

The code in this repository is under the [MIT License](LICENSE). The vendored Dioxus code in `vendor/` keeps its own MIT/Apache-2.0 licence.
