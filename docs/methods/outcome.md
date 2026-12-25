# Methods: outcome

## Equilibrium::new

Builds an `Equilibrium` from `t` (K), `n_total` (total gas moles) and `iterations`. The values are stored as given; nothing is checked and no equation is evaluated.

## Rocket::from_array

Builds a `Rocket` from an array of 9 values in the order `t_chamber`, `t_throat`, `pt_pc`, `t_exit`, `velocity_exit`, `area_ratio`, `cstar`, `cf`, `isp_vacuum`. The values are stored as given; nothing is checked.
