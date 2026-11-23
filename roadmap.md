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
