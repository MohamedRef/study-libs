# Adoption

| Capability | Batna | Steps | Kabar |
| --- | --- | --- | --- |
| Lesson scheduling | [Merged #1451](https://github.com/MohamedRef/Batna-app/pull/1451) | [Merged #858](https://github.com/MohamedRef/Steps-app/pull/858) | [Merged #755](https://github.com/MohamedRef/Kabar-app/pull/755) |
| Download progress | [#1452](https://github.com/MohamedRef/Batna-app/pull/1452) | [#859](https://github.com/MohamedRef/Steps-app/pull/859) | [#756](https://github.com/MohamedRef/Kabar-app/pull/756) |

All three apps pin [update-ui-v0.1.0](https://github.com/MohamedRef/study-libs/tree/update-ui-v0.1.0)
at `7d9c0e62a3f39e622e161d322690a194a4a65c9d` for both packages. The
integrations passed their pull request checks. This revision is present on each
app’s main branch and is available for its next release.

The first scheduler integration used
[scheduler-v0.1.0](https://github.com/MohamedRef/study-libs/tree/scheduler-v0.1.0)
at `c90f4410f7cc26b309c4ac9c02eab1c57fb9b129`. The three source baselines
were Batna `f40bddad`, Steps `8045d541` and Kabar `d5876ae6`. Their
scheduler files were identical. The existing application module remains an
import facade, so call sites keep their established paths.

To roll back an integration, revert the corresponding consumer change, including
Cargo.lock, and run the app's checks. The scheduler tag provides the previous
consumer pin for a rollback of the download progress integration.
