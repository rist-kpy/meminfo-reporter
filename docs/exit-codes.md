# Exit codes

The command returns a small set of codes so shell checks can branch on pressure.

| Code | Meaning |
| --- | --- |
| 0 | Below the warning threshold |
| 1 | At or above the warning threshold |
| 2 | At or above the critical threshold |
| 3 | Invalid arguments or unreadable meminfo file |

`--warn` must be lower than `--critical`. Both values are percentages from 0 to 100.
