# Shared library roadmap

## Foundation

The first package owns the deterministic lesson allocator. Its API accepts
lessons and the available time for each study day. The product adapters
choose eligible lessons, the study calendar and the review or exam budget.

The shared update progress view handles download totals, percentages and the
transition to verification. Each app supplies its locale, number formatting and
theme through an adapter.

## Next packages

| Track | Candidates | Acceptance evidence |
| --- | --- | --- |
| User interface | Accessible controls, responsive lesson layouts and token mappings | Representative screens in each app at phone, tablet and desktop widths. Keyboard, touch, RTL and LTR checks |
| Learning and content | Review scheduling, reusable question interactions, archive and Anki packaging | Replay equivalent review histories and verify that existing exports and authored content remain usable |
| Storage and services | Read-only queries, wire compatibility fixtures and reusable retry behavior | Old and new builds agree on stored data and wire messages. Offline and retry paths preserve user progress |
| Platform and delivery | Platform bridges, update verification and reusable build checks | Clean builds on supported targets. Keep each app's release identities, signatures and credentials with that app |

Create a package when consumers can agree on its inputs, outputs and compatibility
rules. Keep product-specific rendering, curriculum and settings in the owning app.

## Remaining migration inventory

This is the sequencing baseline agreed for the next batches. The line counts
are inventory estimates before comparison with the adoption register. The
listed rows total 4,530 lines across all three apps and 43,550 across Steps and
Batna. Recount remaining implementation at the pinned revisions when starting
each row. A row closes when its consumers have adopted it and passed their
checks.

| Phase | Rows | Listed lines | Acceptance |
| --- | --- | ---: | --- |
| 1 | 1, 2, 3, 8, 9, 10, 13 | 10,780 | Verify side-by-side behavior and keep each app's build, back and overlay rules. |
| 2 | 4, 5, 11, 12, 14, 15, 22 | 10,840 | Exercise download states, durable queue behavior, layout, and existing content. |
| 3 | 16, 17, 21 | 12,600 | Run lesson, update and study flows through their real entry points, including failure and resume. |
| 4 | 6, 7, 18, 19, 20 | 13,860 | Establish released-version fixtures before moving auth, sync, scheduling or storage. |

| Row | Consumers | Capability |
| --- | --- | --- |
| 1 | All three | Release and CI scripts |
| 2 | All three | Checks for interactive controls with no action |
| 3 | All three | Android Back and settings panel |
| 4 | All three | Update screens and changelog |
| 5 | All three | Saving and sync queue |
| 6 | All three | Server authentication |
| 7 | All three | Sync protocol |
| 8 | Steps and Batna | Reminders, speech, background work and web helpers |
| 9 | Steps and Batna | Statistics and charts |
| 10 | Steps and Batna | Settings, personal questions and catch-up planner |
| 11 | Steps and Batna | Cases and lectures |
| 12 | Steps and Batna | Oral review |
| 13 | Steps and Batna | Glossary and notes sheets |
| 14 | Steps and Batna | Device service and web adapter |
| 15 | Steps and Batna | Shared CSS |
| 16 | Steps and Batna | Lesson player |
| 17 | Steps and Batna | Updater |
| 18 | Steps and Batna | Sync engine |
| 19 | Steps and Batna | Scheduling and grading |
| 20 | Steps and Batna | Persistence and database |
| 21 | Steps and Batna | Study session |
| 22 | Steps and Batna | Content tools |

Each app owns the Today screen, its composition, content, localized copy and
routes. Shared agenda controls, layout and calculations are imported by those
screens. Kabar owns its language-specific learning activities and curriculum.
Keep app-specific release identities with their owners. The
[adoption register](adoption.md) records portions already shared.

### Evidence from phase 1

- Row 1 shares the toolchain installer and calendar versioning action. The
  local release command, signing, package checks and other release scripts
  still require migration or an explicit product boundary.
- Row 2 uses the common source audit in all three apps. App-specific policies
  and behavioral screen tests remain with their products.
- Row 3 shares the WebView controller, Rust route history, Settings keyboard
  boundary and Settings navigation. The native Kotlin bridge and on-device
  Back validation remain app work.

## Keeping consumers current

1. Review the shared change here with tests for the behavior and a note about
   affected apps.
2. Pin the reviewed commit in each affected app and commit its lockfile.
   Link the app pull requests in the adoption register.
3. Validate the app's real user paths through its CI and publish through its
   existing release pipeline when an application release is requested.

To restore a prior library revision, revert the consumer's pin and lockfile and
run its checks. When a future migration changes stored data or wire formats,
record the supported version combinations before promoting it.
