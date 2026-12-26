# Methods: nasa7

## Nasa7::new

Stores the data of one species: bounds `t_low < t_mid < t_high` (K) and the 7 coefficients `a1 .. a7` of each interval (`low` on `[t_low, t_mid]`, `high` on `(t_mid, t_high]`; `t = t_mid` takes `low`). No equation is evaluated here. Checks in order: `t_low` finite and > 0, `t_mid` finite and > `t_low`, `t_high` finite and > `t_mid`, then every coefficient of `low` and `high` finite (`InvalidInput`). Continuity between the intervals is not checked. The crate holds no species data.
