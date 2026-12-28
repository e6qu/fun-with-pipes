# FreeBSD math library methods

`ln`, `exp`, `erf`, `erfc` and `ln-gamma` in [lib/special.fwp](../../lib/special.fwp)
use methods and constants from FreeBSD's `msun` at commit `0dd5a5603e7a`. No C file
is copied: the methods are rewritten in fwp, whose compiler embeds that module.

| Source | Used for | Changes |
|---|---|---|
| [e_log.c](https://github.com/freebsd/freebsd-src/blob/0dd5a5603e7a/lib/msun/src/e_log.c) | `ln` | one formula for all inputs |
| [e_exp.c](https://github.com/freebsd/freebsd-src/blob/0dd5a5603e7a/lib/msun/src/e_exp.c) | `exp` | rewritten only |
| [s_erf.c](https://github.com/freebsd/freebsd-src/blob/0dd5a5603e7a/lib/msun/src/s_erf.c) | `erf`, `erfc` | a new last step in `erfc`, which carries the error of its exponential |
| [e_lgamma_r.c](https://github.com/freebsd/freebsd-src/blob/0dd5a5603e7a/lib/msun/src/e_lgamma_r.c) | `ln-gamma` | positive inputs only |

The [original notices](LICENSE.txt) must accompany distributions; native packages
include them as `licenses/msun.txt`.
