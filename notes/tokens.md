# Token use

One row per measured session, newest last (`python3 tools/tokens.py`). Each call re-reads the whole context, so re-read ≈ mean context × calls.

| When | Session | Calls | Context at first plan | Peak | Mean | Compactions | Re-read | Above 200k |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2026-11-28 14:39 | a2584090 | 149 | 172k (call 38) | 332k | 207k | 1 | 30.3M | 19% |
| 2026-11-28 14:46 | a2584090 | 172 | 172k (call 38) | 355k | 226k | 1 | 38.2M | 23% |
| 2026-11-28 21:06 | a2584090 | 230 | 172k (call 38) | 358k | 207k | 2 | 46.7M | 20% |
| 2026-11-28 21:52 | a2584090 | 273 | 172k (call 38) | 358k | 215k | 2 | 57.7M | 20% |
| 2026-11-28 21:52 | a2584090 | 273 | 172k (call 38) | 358k | 215k | 2 | 57.7M | 20% |
| 2026-11-29 18:51 | a2584090 | 459 | 172k (call 38) | 410k | 232k | 3 | 105.1M | 25% |
| 2026-12-01 11:00 | a2584090 | 565 | 172k (call 38) | 410k | 228k | 4 | 127.4M | 24% |
