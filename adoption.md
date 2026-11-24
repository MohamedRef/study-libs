# Adoption

| Capability | Batna | Steps | Kabar |
| --- | --- | --- | --- |
| Lesson scheduling | [Merged #1451](https://github.com/MohamedRef/Batna-app/pull/1451) | [Merged #858](https://github.com/MohamedRef/Steps-app/pull/858) | [Merged #755](https://github.com/MohamedRef/Kabar-app/pull/755) |
| Download progress | [#1452](https://github.com/MohamedRef/Batna-app/pull/1452) | [#859](https://github.com/MohamedRef/Steps-app/pull/859) | [#756](https://github.com/MohamedRef/Kabar-app/pull/756) |
| UI primitives and lesson layout | [Merged #1453](https://github.com/MohamedRef/Batna-app/pull/1453) | [Merged #860](https://github.com/MohamedRef/Steps-app/pull/860) | [Merged #757](https://github.com/MohamedRef/Kabar-app/pull/757) |
| Shared review history, retry and update verification | [Merged #1453](https://github.com/MohamedRef/Batna-app/pull/1453) | [Merged #862](https://github.com/MohamedRef/Steps-app/pull/862) | [Merged #757](https://github.com/MohamedRef/Kabar-app/pull/757) |
| Anki collection encoding | [Merged #1453](https://github.com/MohamedRef/Batna-app/pull/1453) | [Merged #862](https://github.com/MohamedRef/Steps-app/pull/862) | No Anki export |
| Sheet, document picker, metadata and wire fixtures | [Merged #1453](https://github.com/MohamedRef/Batna-app/pull/1453) | [Merged #862](https://github.com/MohamedRef/Steps-app/pull/862) | [Merged #757](https://github.com/MohamedRef/Kabar-app/pull/757) |

The first infrastructure wave used `d60b723ec20c76465be782c4144ad8bfc0cd9b04` in [Steps](https://github.com/MohamedRef/Steps-app/commit/e235491c2b6fefb329b471ef60d96edd2944e818).
Its integration passed lint, tests, content checks, browser regression and Android preview compilation.
The compatibility tests use existing Anki identities and the wire shape of the preceding beta.

Batna used the same revision in [this integration](https://github.com/MohamedRef/Batna-app/commit/07009e79d8aa824822ac16bb1ac485ec2f3c0178).
The integration passed lint, tests, content checks, browser regression and Android compilation.
Batna retains its one-minute retry ceiling, floating info sheets and Anki media.

Kabar used the same revision in [this integration](https://github.com/MohamedRef/Kabar-app/commit/3e68ebb836d16050a4a5e3b47910c651ea735226).
The integration passed lint, tests, settings browser regression and Android compilation.
Kabar retains its review filters, feed asset checks, image chooser and language-learning behavior.

The first scheduler integration used
[scheduler-v0.1.0](https://github.com/MohamedRef/study-libs/tree/scheduler-v0.1.0)
at `c90f4410f7cc26b309c4ac9c02eab1c57fb9b129`. The three source baselines
were Batna `f40bddad`, Steps `8045d541` and Kabar `d5876ae6`. Their
scheduler files were identical. The existing application module remains an
import facade, so call sites keep their established paths.

To roll back an integration, revert the corresponding consumer change, including
Cargo.lock, and run the app's checks. The scheduler tag provides the previous
consumer pin for a rollback of the download progress integration.

## Later integrations

| Capability | Library | Batna | Steps | Kabar |
| --- | --- | --- | --- | --- |
| SQLite worker, lesson focus and settings search surface | [#14](https://github.com/MohamedRef/study-libs/pull/14), [#15](https://github.com/MohamedRef/study-libs/pull/15) | [#1455](https://github.com/MohamedRef/Batna-app/pull/1455) | [#864](https://github.com/MohamedRef/Steps-app/pull/864) | [#759](https://github.com/MohamedRef/Kabar-app/pull/759) |
| Snapshot codec and verified macOS bundle swap | [#16](https://github.com/MohamedRef/study-libs/pull/16) | [#1456](https://github.com/MohamedRef/Batna-app/pull/1456) | [#865](https://github.com/MohamedRef/Steps-app/pull/865) | [#759](https://github.com/MohamedRef/Kabar-app/pull/759) |
| Dioxus renderer, settings matching and review intervals | [#17](https://github.com/MohamedRef/study-libs/pull/17), [#18](https://github.com/MohamedRef/study-libs/pull/18) | [#1457](https://github.com/MohamedRef/Batna-app/pull/1457) | [#865](https://github.com/MohamedRef/Steps-app/pull/865) | [#760](https://github.com/MohamedRef/Kabar-app/pull/760) |
| Anki archive writer | [#19](https://github.com/MohamedRef/study-libs/pull/19) | [#1457](https://github.com/MohamedRef/Batna-app/pull/1457) | [#865](https://github.com/MohamedRef/Steps-app/pull/865) | No Anki export |
| Today agenda, remaining work and progress UI | [#20](https://github.com/MohamedRef/study-libs/pull/20), [#21](https://github.com/MohamedRef/study-libs/pull/21), [#22](https://github.com/MohamedRef/study-libs/pull/22), [#24](https://github.com/MohamedRef/study-libs/pull/24), [#25](https://github.com/MohamedRef/study-libs/pull/25) | [#1457](https://github.com/MohamedRef/Batna-app/pull/1457) | [#866](https://github.com/MohamedRef/Steps-app/pull/866) | [#761](https://github.com/MohamedRef/Kabar-app/pull/761) |
| UI source audit | [#26](https://github.com/MohamedRef/study-libs/pull/26) | [#1458](https://github.com/MohamedRef/Batna-app/pull/1458) | [#867](https://github.com/MohamedRef/Steps-app/pull/867) | [#762](https://github.com/MohamedRef/Kabar-app/pull/762) |
| WebView Back and Settings keyboard | [#28](https://github.com/MohamedRef/study-libs/pull/28), [#29](https://github.com/MohamedRef/study-libs/pull/29) | [#1459](https://github.com/MohamedRef/Batna-app/pull/1459) | [#868](https://github.com/MohamedRef/Steps-app/pull/868) | [#763](https://github.com/MohamedRef/Kabar-app/pull/763) |
| Calendar versioning in CI | [#30](https://github.com/MohamedRef/study-libs/pull/30) | [#1460](https://github.com/MohamedRef/Batna-app/pull/1460) | [#869](https://github.com/MohamedRef/Steps-app/pull/869) | [#764](https://github.com/MohamedRef/Kabar-app/pull/764) |

### Today ownership

- `study-lesson-scheduler` assigns lesson time across the calendar and computes
  progress for a selected day, next lesson, review capacity and work beyond the
  deadline. Steps and Batna also use its estimates for unfinished lesson steps
  and card review time.
- `study-ui` owns the assignment card, summary metrics, lesson actions, day and
  daily-time control behavior, and progress indicators. Apps supply localized
  content and call their own lesson and assessment routes.
- Steps and Batna choose active courses, build the exam calendar, and protect
  the active question session. Each app owns its Today composition and
  localized content. Kabar supplies curriculum levels, Coach
  activities and minutes, and its exercise flow. Each app owns its study
  records, theme and settings storage.

### Verification still required for the broader plan

| Workstream | Remaining evidence and migration |
| --- | --- |
| Design and shell | Audit app-wide search, navigation and nested overlay behavior. Verify mobile keyboard return and layout across supported widths on devices. |
| Learning and content | Compare complete FSRS transitions with replay histories and verify round-trip Anki archives with a compatible reader. Audit shared authoring and pack-reader contracts. |
| Data and cloud | Exercise cross-version restore, pending operations, duplicate and interrupted writes, plus offline web recovery. |
| Platform and delivery | Exercise actual Android providers and macOS update recovery. Measure app build and payload changes and run the previous-pin rollback with retained user progress. |

Library checks establish the package contract. The linked app checks and
releases record consumer verification and promotion independently.
