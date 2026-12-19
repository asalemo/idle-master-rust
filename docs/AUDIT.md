# Library audit · 2.2.0

[Home](README.md) · [Français](AUDIT.fr.md) · [Version 2.2.0](https://github.com/asalemo/idle-master-rust/releases/tag/v2.2.0)

## Why is a game missing from the queue?

The library shows games Idle Master found. The queue includes only eligible games. **0** means Steam reported no remaining drops. **—** means no count is displayed. Check the reason on the same row.

## Find a game

1. [Sign in to Steam](GUIDE.md#saved-sessions-and-counters) and let Idle Master read your badges. Diagnostics on the sign-in screen only checks the local system.
2. Open **Diagnostics → Library audit**. **At last scan** means the list reflects the last scan.
3. Choose **Include account games** to compare badges with games returned by Steam, including games without a detected badge. If the button is disabled during a pass, you can browse existing results and wait for the pass to finish.
4. Search by part of the title or the exact AppID. To see all games with a particular reason, clear the search and select that reason in the **All** menu. Private games are hidden by default. Choose **Private games skipped** or search by exact AppID. Their titles stay hidden.
5. To check a single game, enter its number in the **AppID** field and choose **Check this AppID**. The result appears separately. This check neither starts a game nor changes your queue. Private games and recognized sale badges remain excluded.

**Example.** If the store address contains `/app/12345/`, enter only `12345`. If the row says **Absent from scanned badges** and a direct check returns **2**, go back to the library and choose **Refresh**. If the game is still missing, compare the result with its badge on the same Steam account. A direct check cannot force a game into the queue.

## Read the reason

| Reason shown | What it means and what to do |
|---|---|
| Ready to start | The last scan found remaining drops. Check your selection and queue filters. |
| No drops left | Steam reported zero remaining drops for this badge. The game stays out of the queue. |
| Private games skipped | Steam marks this game as private. You can leave that setting in place. If you change it in Steam, refresh the library. |
| Active games detected | This game was already running. Refresh after closing it. Other running games do not block the entire queue by default. |
| Skipped | The game is excluded from your selection. Add it back in the library if you want to include it. |
| Deferred for 24 h after two passes without drops | Wait for the deferral to expire or choose **Retry now**. A manual skip does not count as a pass without drops. |
| Sale badges excluded | Idle Master recognized an event badge. There is no game to start for that badge. |
| Absent from scanned badges | Another source, such as the account list, includes this game. Check its AppID. This reason tells you nothing about the remaining count. |
| Badge section missing | The individual page lacks the expected badge section. Open the badge in Steam to compare. |
| No counter on badge, Empty counter or Unrecognized counter | The count is uncertain. Choose **Check counters** if available. Unknown values stay out of the total. |

## If results look incomplete

- **Account list unavailable. Partial results.** The comparison covers badges and detected local installations. Try **Include account games** again later.
- **Unreadable badge rows** counts rows that could not be matched to a reliable AppID. The number of missing games may differ.
- The app continues individual checks beyond 24 games. **Finish with current results** keeps completed checks and defers the rest. If Steam limits requests, the app retries automatically a limited number of times.
- The optional **Local badge cache** keeps confirmed individual counts for ten minutes. **Check counters** reads fresh values.

If the game appears but the count stays unchanged, see [Troubleshoot a stalled game](GUIDE.md#privacy-recovery-and-errors) or [Verify cards and rotation](GUIDE.md#verify-cards-and-rotation). When reporting an issue, include the version, operating system, reason and optionally the AppID. Never share cookies or Steam session data.
