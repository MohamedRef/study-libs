# Adoption

| Capability | Batna | Steps | Kabar |
| --- | --- | --- | --- |
| Lesson scheduling | [Merged #1451](https://github.com/MohamedRef/Batna-app/pull/1451) | [Merged #858](https://github.com/MohamedRef/Steps-app/pull/858) | [Merged #755](https://github.com/MohamedRef/Kabar-app/pull/755) |
| Download progress | [#1452](https://github.com/MohamedRef/Batna-app/pull/1452) | [#859](https://github.com/MohamedRef/Steps-app/pull/859) | [#756](https://github.com/MohamedRef/Kabar-app/pull/756) |
| UI primitives and lesson layout | [Merged #1453](https://github.com/MohamedRef/Batna-app/pull/1453) | [Merged #860](https://github.com/MohamedRef/Steps-app/pull/860) | [Merged #757](https://github.com/MohamedRef/Kabar-app/pull/757) |
| Shared review history, retry and update verification | [Merged #1453](https://github.com/MohamedRef/Batna-app/pull/1453) | [Merged #862](https://github.com/MohamedRef/Steps-app/pull/862) | [Merged #757](https://github.com/MohamedRef/Kabar-app/pull/757) |
| Anki collection encoding | [Merged #1453](https://github.com/MohamedRef/Batna-app/pull/1453) | [Merged #862](https://github.com/MohamedRef/Steps-app/pull/862) | No Anki export |
| Sheet, document picker, metadata and wire fixtures | [Merged #1453](https://github.com/MohamedRef/Batna-app/pull/1453) | [Merged #862](https://github.com/MohamedRef/Steps-app/pull/862) | [Merged #757](https://github.com/MohamedRef/Kabar-app/pull/757) |

Steps pins `d60b723ec20c76465be782c4144ad8bfc0cd9b04` on [main](https://github.com/MohamedRef/Steps-app/commit/e235491c2b6fefb329b471ef60d96edd2944e818).
Its integration passed lint, tests, content checks, browser regression and Android preview compilation.
The compatibility tests use existing Anki identities and the wire shape of the preceding beta.

Batna pins the same revision on [main](https://github.com/MohamedRef/Batna-app/commit/07009e79d8aa824822ac16bb1ac485ec2f3c0178).
The integration passed lint, tests, content checks, browser regression and Android compilation.
Batna retains its one-minute retry ceiling, floating info sheets and Anki media.

Kabar pins the same revision on [main](https://github.com/MohamedRef/Kabar-app/commit/3e68ebb836d16050a4a5e3b47910c651ea735226).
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
