### `equilibriumCondensedTp`

- **In plain words:** Finds the gas and solid make-up of a mixture at a set temperature and pressure, when some species are solid or liquid.

- **Call:** `m.f64.equilibriumCondensedTp(system, gas_species, t, p_ratio, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumCondensedTp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `gas_species` (count, no unit), `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `Equilibrium`.

- **Errors:** `gas_species` is the number of species that are gas; the rest are condensed. The call throws when `gas_species` is not valid or the solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumCondensedTp(sc, 2, 1000, 1, options, [0, 0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":1000,"n_total":1.5819767068693298,"iterations":6,"n":[0.5819767068693295,1.0000000000000004,0.4180232931306711],"work":[1,0,0,0,0,1.0000000000000004,1.0000000000000004,0,0,0,-1.0000000000064704,0,0,0,0,1,-22.67714347643748,-22.135818621824566,-6.4659388953750744e-12,-6.403388034317872e-15,-21.67714347643748,-21.67714347643748,-22.67714347643748,-0.5413248546129129,4.1415510733134006e-16,0,-6.462386181696274e-12,4.18372444192836e-23,-6.403388034317872e-15,0,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It solves the gas equilibrium and keeps condensed species at unit activity.

### `equilibriumDerivatives`

- **In plain words:** Tells you how the equilibrium make-up changes when the temperature or the pressure changes a little.

- **Call:** `m.f64.equilibriumDerivatives(system, t, p_ratio, options, n, work)` returns `EquilibriumDerivatives`. `m.f32.equilibriumDerivatives` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `EquilibriumDerivatives`.

- **Errors:** The call throws when an input is not valid or the equilibrium solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumDerivatives(system, 1000, 1, options, [0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":1000,"n_total":1.000000000000005,"iterations":12,"cp_r":3.5045395807736113,"cv_r":2.5045395807736064,"dlnv_dlnt":1,"dlnv_dlnp":-1,"gamma":1.3992749835844571,"gamma_s":1.3992749835844571,"n":[0.00004539786870243476,0.9999546021313026],"work":[1.000000000000005,1.000000000000005,0,-1.000000000000005,1.000000000000005,1.000000000000005,0,-1.000000000000005,6.499546021312976,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It solves the equilibrium, then solves a linear system for the derivatives.

### `equilibriumIonsTp`

- **In plain words:** Finds the make-up of a gas with charged species at a set temperature and pressure.

- **Call:** `m.f64.equilibriumIonsTp(system, charges, electron, t, p_ratio, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumIonsTp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `charges` (one per species, in elementary charges), `electron` (species index), `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `Equilibrium`.

- **Errors:** The call throws when a charge is not finite, `electron` is not a species index, or the solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumIonsTp(si, [0, 1, -1], 2, 1000, 1, options, [0, 0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":1000,"n_total":1.9999957572419733,"iterations":10,"n":[0.000004242758031129511,0.999995757241971,0.999995757241971],"work":[1.0000000000056635,0.9999957572476322,1.0000000000056635,0,0.9999999999876696,-0.9999957572476393,0,0,-1.9999915145199376,-34.740585556766376,17.370292778383188,1.7763643760524986e-15,-21.67714347643748,-16.67714347643748,-16.67714347643748,-12.37029702115022,-0.0000042427670295282606,-0.0000042427670295282606,-1.1338485698355146e-11,-5.661249239631946e-12,-5.668354666989547e-12,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It adds a charge balance to the gas equilibrium.

### `equilibriumNewtonTp`

- **In plain words:** Finds the gas make-up at a set temperature and pressure with the Newton method.

- **Call:** `m.f64.equilibriumNewtonTp(system, t, p_ratio, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumNewtonTp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `t` (K), `p_ratio` (none), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `Equilibrium`.

- **Errors:** The call throws when an input is not valid or the solve does not converge. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumNewtonTp(system, 1000, 1, options, [0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":1000,"n_total":1.0000000000000042,"iterations":12,"n":[0.000045397868702434517,0.9999546021313017],"work":[1.0000000000000078,1.0000000000000078,-6.499546021313026,0,-0.9999999999999998,0,0,0,1,-31.677188875336693,0,0,-10.000045398899214,-0.00004539889921271154,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It uses Newton steps on the element balance.

### `equilibriumNewtonHp`

- **In plain words:** Finds the gas make-up and temperature at a set enthalpy and pressure with the Newton method.

- **Call:** `m.f64.equilibriumNewtonHp(system, h_r, p_ratio, t_start, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumNewtonHp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `h_r` (mol K), `p_ratio` (none), `t_start` (K, first guess), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `Equilibrium`.

- **Errors:** The call throws when an input is not valid or the solve does not converge. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumNewtonHp(system, 0, 1, 2000, options, [0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":2780.856110972388,"n_total":0.9999999999999998,"iterations":12,"n":[0.026700361159664225,0.9732996388403355],"work":[0.9999999999999998,0.9999999999999998,-2.914335439641036e-16,0,-1.0000000000000016,0,0,0,3.8360521376496077,-28.87987758211188,0,8.148050310454673e-17,-3.623078187088232,-0.02706329061691551,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It uses Newton steps on the element balance and the enthalpy.

### `equilibriumNewtonSp`

- **In plain words:** Finds the gas make-up and temperature at a set entropy and pressure with the Newton method.

- **Call:** `m.f64.equilibriumNewtonSp(system, s_r, p_ratio, t_start, options, n, work)` returns `Equilibrium`. `m.f32.equilibriumNewtonSp` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `s_r` (mol), `p_ratio` (none), `t_start` (K, first guess), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `Equilibrium`.

- **Errors:** The call throws when an input is not valid or the solve does not converge. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumNewtonSp(system, 20, 1, 2000, options, [0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"t":227.82355062508034,"n_total":0.999999999999998,"iterations":17,"n":[8.654534749735072e-20,0.999999999999998],"work":[20.000000000000032,20.000000000000032,-804.3723685556988,0,-0.9999999999999966,-0.17499999999999716,0,0,-0.17499999999999716,-60.393618427783196,0,4.0602442043434954e-14,-43.89361842778309,-2.048931263487896e-15,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It uses Newton steps on the element balance and the entropy.

### `equilibriumSoundSpeed`

- **In plain words:** Tells you the speed of sound in a gas that stays in equilibrium.

- **Call:** `m.f64.equilibriumSoundSpeed(system, t, p_ratio, molar_mass, options, n, work)` returns `SoundSpeed`. `m.f32.equilibriumSoundSpeed` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `t` (K), `p_ratio` (none), `molar_mass` (kg/mol, one per species), `options`, `n` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `SoundSpeed`.

- **Errors:** The call throws when an input is not valid or the equilibrium solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.equilibriumSoundSpeed(system, 1000, 1, [0.028, 0.03], options, [0, 0], new Array(128).fill(0))));
  ```

  ```text
  {"sound_speed":622.7427172031787,"n":[0.00004539786870243476,0.9999546021313026],"work":[1.000000000000005,1.000000000000005,0,-1.000000000000005,1.000000000000005,1.000000000000005,0,-1.000000000000005,6.499546021312976,0,1,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It uses the equilibrium derivatives to get the speed of sound.

### `reflectedShock`

- **In plain words:** Tells you the state behind a shock that has bounced off a wall.

- **Call:** `m.f64.reflectedShock(gamma, mach)` returns `ReflectedShock`. `m.f32.reflectedShock` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `gamma` (none, above 1), `mach` (none, above 1).

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `ReflectedShock`.

- **Errors:** The call throws `invalid_input` when `gamma` is not above 1 or `mach` is not above 1. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.reflectedShock(1.4, 2)));
  ```

  ```text
  {"mach":1.7320508075688776,"p_ratio":3.3333333333333344,"rho_ratio":2.250000000000001,"t_ratio":1.4814814814814814}
  ```

- **Method:** It applies the reflected shock relations for a perfect gas.

### `rocketFiniteArea`

- **In plain words:** Tells you the performance of a rocket with a combustor of finite area.

- **Call:** `m.f64.rocketFiniteArea(system, molar_mass, input, n_injector, n_combustor, n_exit, work)` returns `FiniteAreaRocket`. `m.f32.rocketFiniteArea` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** `system`, `molar_mass` (kg/mol), `input` (`h_r`, `pinj_ratio`, `pinj_pe`, `ac_at`), `n_injector`, `n_combustor`, `n_exit` (mol), `work`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `FiniteAreaRocket`.

- **Errors:** The call throws when an input is not valid or a solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.rocketFiniteArea(system, [0.03, 0.03], { h_r: 0, pinj_ratio: 100, pinj_pe: 50, ac_at: 3 }, [0, 0], [0, 0], [0, 0], new Array(256).fill(0))));
  ```

  ```text
  {"injector_t":2780.856110972388,"injector_p_ratio":100,"injector_velocity":0,"injector_n_total":1.0000000000000002,"combustor_t":2761.61353588194,"combustor_p_ratio":94.92751265323464,"combustor_velocity":202.23315256160205,"combustor_n_total":1.0000000000000002,"p_inf_ratio":97.48890707097105,"t_chamber":2780.856110972388,"t_throat":2357.4579256830957,"pt_pc":0.5343120045777989,"t_exit":948.7424875695658,"velocity_exit":1924.1176900773016,"area_ratio":5.141496296752688,"cstar":1295.5832559029536,"cf":1.4851362745779642,"isp_vacuum":2060.7739869318866,"n_injector":[0.026700361159664166,0.9732996388403361],"n_combustor":[0.02605686953609973,0.9739431304639005],"n_exit":[0.000026448942993572444,0.9999735510570051],"work":[0.9999999999999987,0.9999999999999987,0,-0.9999999999999987,-31.34012811886822,0,-10.54029436289431,-0.000026449292774321433,-21.49298093653385,-32.03324885013539,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It solves the injector, combustor and exit states in turn.

### `rocketFiniteAreaWithOptions`

- **In plain words:** Does the same as `rocketFiniteArea` and lets you set the solver options.

- **Call:** `m.f64.rocketFiniteAreaWithOptions(system, molar_mass, input, options, n_injector, n_combustor, n_exit, work)` returns `FiniteAreaRocket`. `m.f32.rocketFiniteAreaWithOptions` has the same arguments and rounds floating inputs to single precision inside the module.

- **Inputs:** as for `rocketFiniteArea`, with `options` after `input`.

- **Result:** A record of numbers. The moles are in `n` and the workspace is in `work`. In TypeScript the type is `FiniteAreaRocket`.

- **Errors:** The call throws when an input is not valid or a solve fails. Read `error.code` for the kind and `error.input` for the name of the argument to correct.

- **Example:**

  ```js
  console.log(JSON.stringify(m.f64.rocketFiniteAreaWithOptions(system, [0.03, 0.03], { h_r: 0, pinj_ratio: 100, pinj_pe: 50, ac_at: 3 }, options, [0, 0], [0, 0], [0, 0], new Array(256).fill(0))));
  ```

  ```text
  {"injector_t":2780.856110972388,"injector_p_ratio":100,"injector_velocity":0,"injector_n_total":1.0000000000000002,"combustor_t":2761.6135358819524,"combustor_p_ratio":94.92751265323442,"combustor_velocity":202.23315256160967,"combustor_n_total":0.9999999999999993,"p_inf_ratio":97.48890707097553,"t_chamber":2780.856110972388,"t_throat":2357.457774126342,"pt_pc":0.5343118757147682,"t_exit":948.7424875695475,"velocity_exit":1924.1176900773169,"area_ratio":5.141496296752746,"cstar":1295.5832559029725,"cf":1.4851362745779542,"isp_vacuum":2060.773986931899,"n_injector":[0.026700361159664166,0.9732996388403361],"n_combustor":[0.026056869536100008,0.9739431304638994],"n_exit":[0.000026448942993567182,0.9999735510570117],"work":[1.0000000000000053,1.0000000000000053,0,-1.0000000000000018,-31.340128118868346,0,-10.540294362894508,-0.00002644929276777094,-21.492980936533783,-32.03324885013552,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0]}
  ```

- **Method:** It is `rocketFiniteArea` with your `options`.

