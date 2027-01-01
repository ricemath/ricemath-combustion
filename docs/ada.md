# Ada package Ricemath_Combustion

An Ada 2022 port of every public function of ricemath-combustion that this page lists. The code is in `ada/`.

**Languages:** [Rust](https://github.com/ricemath/ricemath-combustion/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-combustion/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-combustion/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-combustion/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-combustion/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-combustion/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-combustion/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-combustion/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-combustion/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-combustion/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-combustion/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-combustion/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-combustion/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-combustion/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-combustion/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-combustion/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-combustion/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-combustion/blob/main/vb/README.md)

## What the library does

The library works out the heat and the chemistry of burning gases. It finds the mix of gases at a given temperature and pressure. It finds the flame temperature of a fuel and an oxidizer. It gives the speed and the thrust of a rocket nozzle. It holds no data of real substances: you give the data of each species.

## Install

Install with `alr with ricemath_combustion --use=<path of the copy>/ada`. If the registry does not have this version, build it from the source. Make a copy of this repository, then add the library to your crate with its path:

```sh
git clone https://github.com/ricemath/ricemath-combustion
cd <your crate>
alr with ricemath_combustion --use=<path of the copy>/ada
```

To build the library alone from the copy:

```sh
cd ricemath-combustion/ada
alr build
```

You can also build with `gprbuild -P ada/ricemath_combustion.gpr`. The library needs GNAT with Ada 2022 support.

## Use

Each package is generic in the floating point type `Real`. Use `Float` or `Long_Float`. The package `Ricemath_Combustion` holds the types for both: `Ricemath_Combustion.Single` and `Ricemath_Combustion.Double`. Pass the `Data` package of the same type to each generic package.

Each function returns a `Status` and gives its result in an `out` parameter. A `Status` with the kind `Success` means that the call worked. Any other kind is an error. Units are the units of the Rust functions: K, mol, and R-scaled quantities (Cp/R, H/R in mol K, S/R in mol).

Not in this language: frozen_gamma, frozen_sound_speed, rocket_frozen, rocket_shifting.

## Functions

### equilibrium_ions_work_len

**In plain words:** Tells you how much work memory to reserve for ion equilibrium.

`Equilibrium_Ions_Work_Len (Elements, Species)` in the generic package `Ricemath_Combustion_Equilibrium_Ions` returns the number of floating workspace values. Counts are dimensionless; the bound matches the C helper.

### equilibrium_ions_tp

**In plain words:** Finds charged gas amounts while keeping total charge zero.

Instantiate `Ricemath_Combustion_Equilibrium_Ions` with the real type, numeric data package, temperature-range procedure and Gibbs function, as for the other equilibrium packages. `Equilibrium_Ions_TP (System, Charges, Electron, T, P_Ratio, Options, N, Work, Result)` returns `Status`. `Charges` contains signed integer charges; `Electron` is a zero-based index of the atomless species with charge -1. `T` is in K, pressure is a reference ratio, and the returned moles include electrons. The caller supplies all species data and reserves work using `Equilibrium_Ions_Work_Len`. The solver checks charges, electron, formula and TP inputs in order. The synthetic replay is `ada/tests/ions_tests.adb`.


### Error_Text

**In plain words:** Gives the text of an error status. The text is the same as the text of the Rust error.

**Where:** the package `Ricemath_Combustion`.

**Ada call:**

```ada
function Error_Text (Value : Status) return String
with
  Pre =>
    (case Value.Kind is
       when Invalid_Input =>
         Value.Name_Length <= Natural'Last - 16
         and then Value.Reason_Length
                  <= Natural'Last - 16 - Value.Name_Length,
       when Out_Of_Range  => Value.Name_Length <= Natural'Last - 53,
       when No_Solution   => Value.Reason_Length <= Natural'Last - 13,
       when others        => True);
```

**Units, limits and errors:** The returned text must fit in the index range of String.

**Example:**

```ada
Status := Ricemath_Combustion.Error_Text ();
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Solve_Dense

**In plain words:** Solves a small set of linear equations. The equilibrium solver uses it, and you can use it too.

**Where:** the generic package `Ricemath_Combustion_Linalg`.

**Ada call:**

```ada
function Solve_Dense
  (N : Natural; A, B : in out Data.Real_Array)
   return Ricemath_Combustion.Status;
```

**Units, limits and errors:** Solve A*x=b in place by first-largest partial pivoting; no units. Check a (n*n finite entries, n>=1), then b (n finite entries). Invalid_Input names a or b; Singular reports a zero or NaN pivot.

**Example:**

```ada
Status := Dense.Solve_Dense (N, A, B);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Mixture_Cp_R

**In plain words:** Tells you how much heat a gas mixture needs to warm up by one degree at constant pressure. You need it for heat balances. The result is divided by the gas constant.

**Where:** the generic package `Ricemath_Combustion_Mixture`.

**Ada call:**

```ada
function Mixture_Cp_R
  (Thermo : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
   return Status;
```

**Units, limits and errors:** Cp/R = sum n_j cp_j/R, in mol. Errors: n, t, species range.

**Example:**

```ada
Status := Mix.Mixture_Cp_R (Thermo, N, T, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Mixture_H_R

**In plain words:** Tells you how much heat energy a gas mixture holds at constant pressure. Use it in energy balances for burners that run at constant pressure.

**Where:** the generic package `Ricemath_Combustion_Mixture`.

**Ada call:**

```ada
function Mixture_H_R
  (Thermo : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
   return Status;
```

**Units, limits and errors:** H/R = t sum n_j h_j/(R*t), in mol K. Errors: n, t, species range.

**Example:**

```ada
Status := Mix.Mixture_H_R (Thermo, N, T, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Mixture_S_R

**In plain words:** Tells you the entropy of a gas mixture. Use it to follow a smooth expansion, where the entropy stays the same.

**Where:** the generic package `Ricemath_Combustion_Mixture`.

**Ada call:**

```ada
function Mixture_S_R
  (Thermo     : Thermo_Array;
```

**Units, limits and errors:** S/R = sum n_j (s_j/R - ln(n_j/N) - ln p), in mol, for n_j > 0. Errors: n, t, p_ratio, then species range (including zero moles).

**Example:**

```ada
Status := Mix.Mixture_S_R (Thermo);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Temperature_From_Enthalpy

**In plain words:** Tells you the temperature of a mixture when you know how much heat energy it holds. The make-up of the mixture stays the same.

**Where:** the generic package `Ricemath_Combustion_Mixture`.

**Ada call:**

```ada
function Temperature_From_Enthalpy
  (Thermo : Thermo_Array; N : Real_Array; H_R : Real; Value : out Real)
   return Status;
```

**Units, limits and errors:** Root of H/R - h_r at fixed n, in K. Errors: n, h_r; No_Solution for disjoint ranges or no bracket; species errors; No_Convergence.

**Example:**

```ada
Status := Mix.Temperature_From_Enthalpy (Thermo, N, H_R, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Temperature_From_Entropy

**In plain words:** Tells you the temperature of a mixture after a smooth change that keeps the entropy and sets a new pressure. The make-up stays the same.

**Where:** the generic package `Ricemath_Combustion_Mixture`.

**Ada call:**

```ada
function Temperature_From_Entropy
  (Thermo       : Thermo_Array;
```

**Units, limits and errors:** Root of S/R - s_r at fixed n and p, in K. Errors: n, s_r, p_ratio; No_Solution for disjoint ranges or no bracket; No_Convergence.

**Example:**

```ada
Status := Mix.Temperature_From_Entropy (Thermo);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Equilibrium_Work_Len

**In plain words:** Tells you how much work space the equilibrium functions need. Ask it before you make the work list.

**Where:** the generic package `Ricemath_Combustion_Equilibrium_TP`.

**Ada call:**

```ada
function Equilibrium_Work_Len (Elements, Species : Natural) return Natural;
```

**Units, limits and errors:** (elements+1)*(elements+2)+2*species values, not bytes. Counts have no units; no errors.

**Example:**

```ada
Status := Tp.Equilibrium_Work_Len ();
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Check_Inputs

**In plain words:** Checks the shared inputs of the two equilibrium functions and gives the first fault.

**Where:** the generic package `Ricemath_Combustion_Equilibrium_TP`.

**Ada call:**

```ada
function Check_Inputs
  (S : Data.System; P : Real; O : Data.Options; N, W : Data.Real_Array)
   return Ricemath_Combustion.Status;
```

**Units, limits and errors:** Shared TP/HS validation: P is dimensionless, N is in mol, W is work. Invalid_Input: p_ratio, tol, max_iter, n length, work length, in order.

**Example:**

```ada
Status := Tp.Check_Inputs (S, P, O, N, W);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Search_Range

**In plain words:** Finds the temperature range that all species share.

**Where:** the generic package `Ricemath_Combustion_Equilibrium_TP`.

**Ada call:**

```ada
function Search_Range
  (Species : Data.Thermo_Array; Lo, Hi : out Real)
   return Ricemath_Combustion.Status;
```

**Units, limits and errors:** Common species range in K; No_Solution if it is empty.

**Example:**

```ada
Status := Tp.Search_Range (Species, Lo, Hi);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Equilibrium_TP

**In plain words:** Tells you which gases are in a mixture at a known temperature and pressure, after all reactions have settled.

**Where:** the generic package `Ricemath_Combustion_Equilibrium_TP`.

**Ada call:**

```ada
function Equilibrium_TP
  (System     : Data.System;
```

**Units, limits and errors:** Minimize sum n_j*(g_j/(R*t)+ln(n_j/N)+ln p) subject to A*n=b. T is in K, P_Ratio has no unit, N and element totals are in mol. System must have valid species, formula and totals, as in System::new. Errors in order: No_Solution for disjoint ranges; t (Invalid_Input or Out_Of_Range); p_ratio, tol, max_iter, n, work (Invalid_Input). Species errors, Singular and No_Convergence pass through. Positive finite N starts warm; otherwise start with 0.1/species mol. Work is caller-owned; one extra iteration counts toward Max_Iter.

**Example:**

```ada
Status := Tp.Equilibrium_TP (System);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Equilibrium_HP

**In plain words:** Tells you the temperature and the make-up of a burnt gas when you know its heat energy and the pressure. Use it for a flame in which the gases break apart.

**Where:** the generic package `Ricemath_Combustion_Equilibrium_HS`.

**Ada call:**

```ada
function Equilibrium_HP
  (System       : Data.System;
```

**Units, limits and errors:** Root of H(n_eq(t),t)/R - h_r, with TP equilibrium and warm starts. H_R is in mol K, P_Ratio is dimensionless, result T in K and N in mol. Valid System as in System::new. Invalid_Input: h_r, p_ratio, tol, max_iter, n length, work length, in order. No_Solution for disjoint ranges; TP and root errors pass through.

**Example:**

```ada
Status := Hs.Equilibrium_HP (System);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Equilibrium_SP

**In plain words:** Tells you the temperature and the make-up of a gas after a smooth change that keeps its entropy at a new pressure.

**Where:** the generic package `Ricemath_Combustion_Equilibrium_HS`.

**Ada call:**

```ada
function Equilibrium_SP
  (System       : Data.System;
```

**Units, limits and errors:** Root of S(n_eq(t),t,p)/R - s_r, including ideal mixing. S_R is in mol, P_Ratio is dimensionless, result T in K and N in mol. Errors as HP, with s_r in place of h_r. No_Solution at a solvable range edge; No_Convergence and Singular propagate after retry.

**Example:**

```ada
Status := Hs.Equilibrium_SP (System);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Mixture_U_R

**In plain words:** Tells you how much heat energy a gas holds in a closed box of fixed size. Use it for explosions in closed vessels.

**Where:** the generic package `Ricemath_Combustion_Flame`.

**Ada call:**

```ada
function Mixture_U_R
  (Sp : Thermo_Array; N : Real_Array; T : Real; Value : out Real)
   return Status;
```

**Units, limits and errors:** U/R = H/R - (sum n_j) t, in mol K. Errors: those of Mixture_H_R.

**Example:**

```ada
Status := Flame.Mixture_U_R (Sp, N, T, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Flame_Temperature_HP

**In plain words:** Tells you how hot a flame gets at constant pressure when you know the burnt gases. Use it for open burners.

**Where:** the generic package `Ricemath_Combustion_Flame`.

**Ada call:**

```ada
function Flame_Temperature_HP
  (Sp    : Thermo_Array;
```

**Units, limits and errors:** T in K with H_products(T) = H_reactants(t_reactants). Errors in order: reactants, range (No_Solution), t_reactants, products; then No_Solution (no bracket) or No_Convergence.

**Example:**

```ada
Status := Flame.Flame_Temperature_HP (Sp);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Flame_Temperature_UV

**In plain words:** Tells you how hot a flame gets in a closed box of fixed size when you know the burnt gases. Use it for closed vessels.

**Where:** the generic package `Ricemath_Combustion_Flame`.

**Ada call:**

```ada
function Flame_Temperature_UV
  (Sp    : Thermo_Array;
```

**Units, limits and errors:** The same with U/R (constant volume).

**Example:**

```ada
Status := Flame.Flame_Temperature_UV (Sp);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Explosion_Pressure_Ratio

**In plain words:** Tells you how many times the pressure rises when a mixture burns in a closed vessel.

**Where:** the generic package `Ricemath_Combustion_Flame`.

**Ada call:**

```ada
function Explosion_Pressure_Ratio
  (Nr : Real_Array; Tr : Real; Np : Real_Array; Tp : Real; Value : out Real)
   return Status;
```

**Units, limits and errors:** p2/p1 = (sum products) t_products / ((sum reactants) t_reactants), no unit. Errors: reactants, t_reactants, products, t_products.

**Example:**

```ada
Status := Flame.Explosion_Pressure_Ratio (Nr, Tr, Np, Tp, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### CJ_Detonation

**In plain words:** Tells you how a detonation wave moves through a gas. A detonation is a flame that moves faster than sound.

**Where:** the generic package `Ricemath_Combustion_Flame`. The result type `CJ_Values` is in the same package.

**Ada call:**

```ada
type CJ_Values is record
   Mach      : Real;
   P_Ratio   : Real;
   Rho_Ratio : Real;
   T_Ratio   : Real;
end record;
function CJ_Detonation
  (Gamma, Q_RT : Real; Value : out CJ_Values) return Status;
```

**Units, limits and errors:** `Gamma` is above 1, no unit. `Q_RT` is the heat released divided by R times the start temperature, 0 or more, no unit. `Value` holds the Mach number of the wave and the ratios of pressure, density and temperature behind it, in the order of the Rust result. With `Q_RT` = 0 all four are 1. Errors, in order: `gamma`, then `q_rt` (kind `Invalid_Input`, with the argument name in `Name`). The kind `No_Solution` means that the result is not finite.

**Example:**

```ada
Status := Flame.CJ_Detonation (1.4, 0.0, Detonation);
Put_Line
  (Detonation.Mach'Image & Detonation.P_Ratio'Image
   & Detonation.Rho_Ratio'Image & Detonation.T_Ratio'Image);
```

The status is `Success`. The output is four values of 1.0. The Ada test checks all four fields.

### Element_Totals

**In plain words:** Counts how many atoms of each element are in a mixture. You need these totals before you ask for an equilibrium.

**Where:** the generic package `Ricemath_Combustion_Reaction`.

**Ada call:**

```ada
function Element_Totals
  (Formula : Real_Array; N : Real_Array; B : out Real_Array) return Status;
```

**Units, limits and errors:** b_i = sum_j formula(i,j) n_j, in mol. Formula: one row per element. Errors: b (empty), n (moles or size), formula (not finite).

**Example:**

```ada
Status := Reaction.Element_Totals (Formula, N, B);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Stoichiometric_Ratio

**In plain words:** Tells you how much oxidizer a fuel needs to burn completely. You need it to set up a fuel mixture.

**Where:** the generic package `Ricemath_Combustion_Reaction`.

**Ada call:**

```ada
function Stoichiometric_Ratio
  (Valence, Fuel, Oxidizer : Real_Array; Value : out Real) return Status;
```

**Units, limits and errors:** Mol oxidizer per mol fuel, no unit: -(v.f)/(v.o). Errors: fuel, oxidizer (length), valence, fuel, oxidizer (finite); No_Solution when the fuel sum <= 0 or the oxidizer sum >= 0.

**Example:**

```ada
Status := Reaction.Stoichiometric_Ratio (Valence, Fuel, Oxidizer, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Equivalence_Ratio

**In plain words:** Tells you if a fuel mixture has more fuel than it needs (above 1) or less (below 1). Use it to name the kind of mixture.

**Where:** the generic package `Ricemath_Combustion_Reaction`.

**Ada call:**

```ada
function Equivalence_Ratio
  (Valence, Fuel, Oxidizer : Real_Array; Ratio : Real; Value : out Real)
   return Status;
```

**Units, limits and errors:** phi = stoich ratio / ratio, no unit. Errors: as above, then ratio.

**Example:**

```ada
Status := Reaction.Equivalence_Ratio (Valence, Fuel, Oxidizer, Ratio, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Reaction_H_R

**In plain words:** Tells you how much heat a reaction gives or takes. A negative result means the reaction gives heat.

**Where:** the generic package `Ricemath_Combustion_Reaction`.

**Ada call:**

```ada
function Reaction_H_R
  (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
   return Status;
```

**Units, limits and errors:** Delta H/R = t sum nu_j h_j/(R t), in K. Errors: nu, species.

**Example:**

```ada
Status := Reaction.Reaction_H_R (Sp, Nu, T, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Reaction_Ln_Kp

**In plain words:** Tells you which side of a reaction the balance favors. A large result means more products at equilibrium.

**Where:** the generic package `Ricemath_Combustion_Reaction`.

**Ada call:**

```ada
function Reaction_Ln_Kp
  (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
   return Status;
```

**Units, limits and errors:** ln Kp = -sum nu_j g_j/(R t), no unit. Errors: nu, species.

**Example:**

```ada
Status := Reaction.Reaction_Ln_Kp (Sp, Nu, T, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Reaction_S_R

**In plain words:** Tells you how much the disorder of the energy changes in a reaction.

**Where:** the generic package `Ricemath_Combustion_Reaction`.

**Ada call:**

```ada
function Reaction_S_R
  (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
   return Status;
```

**Units, limits and errors:** Delta S/R = sum nu_j s_j/R, no unit. Errors: nu, species.

**Example:**

```ada
Status := Reaction.Reaction_S_R (Sp, Nu, T, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Reaction_Cp_R

**In plain words:** Tells you how the heat of a reaction changes when the temperature rises.

**Where:** the generic package `Ricemath_Combustion_Reaction`.

**Ada call:**

```ada
function Reaction_Cp_R
  (Sp : Thermo_Array; Nu : Real_Array; T : Real; Value : out Real)
   return Status;
```

**Units, limits and errors:** Delta Cp/R = sum nu_j cp_j/R, no unit. Errors: nu, species.

**Example:**

```ada
Status := Reaction.Reaction_Cp_R (Sp, Nu, T, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Reaction_Ln_Kc

**In plain words:** Tells you which side of a reaction the balance favors, in terms of concentration and not pressure.

**Where:** the generic package `Ricemath_Combustion_Reaction`.

**Ada call:**

```ada
function Reaction_Ln_Kc
  (Sp : Thermo_Array; Nu : Real_Array; T, P_Ref : Real; Value : out Real)
   return Status;
```

**Units, limits and errors:** ln Kc = ln Kp - (sum nu) ln(R t/p_ref). Errors: nu, p_ref, species.

**Example:**

```ada
Status := Reaction.Reaction_Ln_Kc (Sp, Nu, T, P_Ref, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Arrhenius_Rate

**In plain words:** Tells you how fast a reaction goes at a given temperature.

**Where:** the generic package `Ricemath_Combustion_Reaction`.

**Ada call:**

```ada
function Arrhenius_Rate
  (A, B, Ea_R, T : Real; Value : out Real) return Status;
```

**Units, limits and errors:** k = a t^b exp(-ea_r/t), with ea_r in K. Errors: a, b, ea_r, t, result.

**Example:**

```ada
Status := Reaction.Arrhenius_Rate (A, B, Ea_R, T, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Reverse_Rate_Constant

**In plain words:** Tells you how fast a reaction runs backward when you know its forward speed and its balance.

**Where:** the generic package `Ricemath_Combustion_Reaction`.

**Ada call:**

```ada
function Reverse_Rate_Constant
  (Kf, Ln_Kc : Real; Value : out Real) return Status;
```

**Units, limits and errors:** kr = kf exp(-ln_kc). Errors: kf, ln_kc, result.

**Example:**

```ada
Status := Reaction.Reverse_Rate_Constant (Kf, Ln_Kc, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Rate_Of_Progress

**In plain words:** Tells you how fast a reaction moves forward, net of the backward movement.

**Where:** the generic package `Ricemath_Combustion_Reaction`.

**Ada call:**

```ada
function Rate_Of_Progress
  (Kf, Kr : Real; Conc, Nu : Real_Array; Value : out Real) return Status;
```

**Units, limits and errors:** Net rate = kf prod c^-nu - kr prod c^nu, in concentration/time. Errors: kf, kr, conc, nu, result.

**Example:**

```ada
Status := Reaction.Rate_Of_Progress (Kf, Kr, Conc, Nu, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Characteristic_Velocity

**In plain words:** Tells you how well a rocket chamber turns heat into thrust. A higher number means a better engine for the same nozzle.

**Where:** the generic package `Ricemath_Combustion_Rocket_Gamma`.

**Ada call:**

```ada
function Characteristic_Velocity
  (Gamma, R_Specific, T_C : Real; Value : out Real) return Status;
```

**Units, limits and errors:** c* = sqrt(R t) / (sqrt(g) (2/(g+1))^((g+1)/(2(g-1)))), in m/s. R_Specific in J/(kg K), T_C in K. Errors, in order: gamma (finite, above 1), r_specific, t_c (finite, above 0).

**Example:**

```ada
Status := Gas.Characteristic_Velocity (Gamma, R_Specific, T_C, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Thrust_Coefficient

**In plain words:** Tells you how much a nozzle multiplies the chamber pressure into thrust.

**Where:** the generic package `Ricemath_Combustion_Rocket_Gamma`.

**Ada call:**

```ada
function Thrust_Coefficient
  (Gamma, Pe_Pc, Pa_Pc, Area_Ratio : Real; Value : out Real) return Status;
```

**Units, limits and errors:** Cf = sqrt(2 g^2/(g-1) (2/(g+1))^((g+1)/(g-1)) (1-pe^((g-1)/g))) + (pe - pa) area_ratio, no unit. Errors: gamma, pe_pc (finite, above 0, at most 1), pa_pc (finite, at least 0), area_ratio (finite, >= 1).

**Example:**

```ada
Status := Gas.Thrust_Coefficient (Gamma, Pe_Pc, Pa_Pc, Area_Ratio, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Exhaust_Velocity

**In plain words:** Tells you how fast the gas leaves the nozzle.

**Where:** the generic package `Ricemath_Combustion_Rocket_Gamma`.

**Ada call:**

```ada
function Exhaust_Velocity
  (Gamma, R_Specific, T_C, Pe_Pc : Real; Value : out Real) return Status;
```

**Units, limits and errors:** v = sqrt(2 g/(g-1) R t (1-pe^((g-1)/g))), in m/s. Errors: gamma, r_specific, t_c, pe_pc.

**Example:**

```ada
Status := Gas.Exhaust_Velocity (Gamma, R_Specific, T_C, Pe_Pc, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Area_Ratio_From_Mach

**In plain words:** Tells you how wide the nozzle must be, compared with its throat, to reach a given Mach number.

**Where:** the generic package `Ricemath_Combustion_Rocket_Gamma`.

**Ada call:**

```ada
function Area_Ratio_From_Mach
  (Gamma, Mach : Real; Value : out Real) return Status;
```

**Units, limits and errors:** A/A* as a function of Mach, no unit. Errors: gamma, mach (above 0).

**Example:**

```ada
Status := Gas.Area_Ratio_From_Mach (Gamma, Mach, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Pressure_Ratio_From_Mach

**In plain words:** Tells you how far the pressure drops in a nozzle at a given Mach number.

**Where:** the generic package `Ricemath_Combustion_Rocket_Gamma`.

**Ada call:**

```ada
function Pressure_Ratio_From_Mach
  (Gamma, Mach : Real; Value : out Real) return Status;
```

**Units, limits and errors:** p/p0 = (1+(g-1)/2 M^2)^(-g/(g-1)), no unit. Errors: gamma, mach.

**Example:**

```ada
Status := Gas.Pressure_Ratio_From_Mach (Gamma, Mach, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Mach_From_Area_Ratio

**In plain words:** Tells you the Mach number at a place in the nozzle when you know its area. A nozzle has two answers, one slower and one faster than sound. You choose.

**Where:** the generic package `Ricemath_Combustion_Rocket_Gamma`.

**Ada call:**

```ada
function Mach_From_Area_Ratio
  (Gamma, Area_Ratio : Real; Supersonic : Boolean; Value : out Real)
   return Status;
```

**Units, limits and errors:** Mach on the chosen branch for A/A*, no unit. Errors: gamma, area_ratio (finite, >= 1); No_Solution without a bracket; root errors.

**Example:**

```ada
Status := Gas.Mach_From_Area_Ratio (Gamma, Area_Ratio, Supersonic, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Normal_Shock

**In plain words:** Tells you what happens to a gas when it crosses a shock wave, a thin front where the gas jumps to a new state.

**Where:** the generic package `Ricemath_Combustion_Rocket_Gamma`.

**Ada call:**

```ada
function Normal_Shock
  (Gamma, Mach : Real; Value : out Shock_Values) return Status;
```

**Units, limits and errors:** Downstream [M2, p2/p1, rho2/rho1, T2/T1, p02/p01], no unit. Errors: gamma, mach (finite, >= 1).

**Example:**

```ada
Status := Gas.Normal_Shock (Gamma, Mach, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Mach_From_Shock_Pressure_Ratio

**In plain words:** Tells you how fast a shock moves when you know how much it raises the pressure.

**Where:** the generic package `Ricemath_Combustion_Rocket_Gamma`.

**Ada call:**

```ada
function Mach_From_Shock_Pressure_Ratio
  (Gamma, P2_P1 : Real; Value : out Real) return Status;
```

**Units, limits and errors:** Upstream Mach from p2/p1, no unit. Errors: gamma, p2_p1 (>= 1).

**Example:**

```ada
Status := Gas.Mach_From_Shock_Pressure_Ratio (Gamma, P2_P1, Value);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Rocket_Finite_Area

**In plain words:** Find the gas states and nozzle performance when the combustion chamber has a finite area.

**Where:** the generic package `Ricemath_Combustion_Rocket_Finite_Area`.

**Ada call:**

```ada
function Rocket_Finite_Area
  (System                          : Data.System;
   Molar_Mass                      : Real_Array;
   Input                           : Finite_Area_Input;
   N_Injector, N_Combustor, N_Exit : in out Real_Array;
   Work                            : in out Real_Array;
   Value                           : out Finite_Area_Rocket) return Status;
```

**Units, limits and errors:** `Input.H_R` is in mol K. `Input.Pinj_Ratio` is the injector pressure over the species reference pressure, `Input.Pinj_Pe` is the injector pressure over the exit pressure (above 1), and `Input.Ac_At` is the combustor area over the throat area (at least 1). `Molar_Mass` is in kg/mol, velocities are in m/s and temperatures in K. Options are (sqrt (epsilon), 200). Errors, in order: `molar_mass`, `h_r`, `pinj_ratio`, `pinj_pe`, `ac_at`, `tol`, `max_iter`, `n_injector`, `n_combustor`, `n_exit`, `work` (kind `Invalid_Input`); `pinj_pe` again when the exit is not below the throat. Equilibrium errors pass through. `No_Solution` means a bad derived state, and `No_Convergence` means the pressure iteration did not finish.

**Example:**

```ada
Status := Fa.Rocket_Finite_Area (System);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

### Rocket_Finite_Area_With_Options

**In plain words:** Find the finite-area chamber and nozzle result with your chosen solve limits.

**Where:** the generic package `Ricemath_Combustion_Rocket_Finite_Area`.

**Ada call:**

```ada
function Rocket_Finite_Area_With_Options
  (System                          : Data.System;
   Molar_Mass                      : Real_Array;
   Input                           : Finite_Area_Input;
   Options             : Data.Options;
   N_Injector, N_Combustor, N_Exit : in out Real_Array;
   Work                            : in out Real_Array;
   Value                           : out Finite_Area_Rocket) return Status;
```

**Units, limits and errors:** `Input.H_R` is in mol K. `Input.Pinj_Ratio` is the injector pressure over the species reference pressure, `Input.Pinj_Pe` is the injector pressure over the exit pressure (above 1), and `Input.Ac_At` is the combustor area over the throat area (at least 1). `Molar_Mass` is in kg/mol, velocities are in m/s and temperatures in K. `Options` holds the tolerance and the iteration limit; `Max_Iter` also limits the outer pressure iteration. Errors, in order: `molar_mass`, `h_r`, `pinj_ratio`, `pinj_pe`, `ac_at`, `tol`, `max_iter`, `n_injector`, `n_combustor`, `n_exit`, `work` (kind `Invalid_Input`); `pinj_pe` again when the exit is not below the throat. Equilibrium errors pass through. `No_Solution` means a bad derived state, and `No_Convergence` means the pressure iteration did not finish.

**Example:**

```ada
Status := Fa.Rocket_Finite_Area_With_Options (System);
if Status.Kind /= Success then
   Put_Line (Error_Text (Status));
end if;
```

## Errors

| Kind | Text from `Error_Text` |
| --- | --- |
| `Invalid_Input` | `invalid input <name>: <reason>` |
| `Out_Of_Range` | `<name> is outside the temperature range of the species data` |
| `No_Solution` | `no solution: <reason>` |
| `No_Convergence` | `no convergence after <n> iterations` |
| `Singular` | `the linear system is singular` |

## Example

The example is in `ada/examples/`. The AUnit test `Docs_Match_Example` keeps the code and the output equal to this page.

<!-- code of ada/examples/combustion_example.adb -->
```ada
with Ricemath_Combustion;
with Ricemath_Combustion_Linalg;
with Ricemath_Combustion_Rocket_Gamma;

package body Combustion_Example is
   package D renames Ricemath_Combustion.Double;
   package Gas is new Ricemath_Combustion_Rocket_Gamma (Long_Float);
   package Dense is new Ricemath_Combustion_Linalg (Long_Float, D);
   use type Ricemath_Combustion.Status_Kind;

   procedure Run (Put : not null Line_Writer) is
      Cstar  : Long_Float;
      Cf     : Long_Float;
      Mach   : Long_Float;
      Shock  : Gas.Shock_Values;
      A      : D.Real_Array (1 .. 4) := [2.0, 1.0, 1.0, 3.0];
      B      : D.Real_Array (1 .. 2) := [5.0, 10.0];
      Flat   : D.Real_Array (1 .. 4) := [1.0, 2.0, 2.0, 4.0];
      Rhs    : D.Real_Array (1 .. 2) := [1.0, 2.0];
   begin
      if Gas.Characteristic_Velocity (1.2, 350.0, 3500.0, Cstar).Kind
        = Ricemath_Combustion.Success
      then
         Put ("cstar =" & Long_Float'Image (Cstar));
      end if;
      if Gas.Thrust_Coefficient (1.2, 0.01, 0.0, 10.0, Cf).Kind
        = Ricemath_Combustion.Success
      then
         Put ("cf =" & Long_Float'Image (Cf));
      end if;
      if Gas.Mach_From_Area_Ratio (1.4, 2.0, True, Mach).Kind
        = Ricemath_Combustion.Success
      then
         Put ("mach =" & Long_Float'Image (Mach));
      end if;
      if Gas.Normal_Shock (1.4, 2.0, Shock).Kind
        = Ricemath_Combustion.Success
      then
         Put ("p2/p1 =" & Long_Float'Image (Shock (2)));
      end if;
      if Dense.Solve_Dense (2, A, B).Kind = Ricemath_Combustion.Success then
         Put ("x =" & Long_Float'Image (B (1)) & Long_Float'Image (B (2)));
      end if;
      Put (Ricemath_Combustion.Error_Text (Dense.Solve_Dense (2, Flat, Rhs)));
   end Run;
end Combustion_Example;
```

<!-- expected output of ada/examples/combustion_example.adb -->
```text
cstar = 1.70662141012214E+03
cf = 1.74452127125606E+00
mach = 2.19719812165219E+00
p2/p1 = 4.50000000000000E+00
x = 1.00000000000000E+00 3.00000000000000E+00
the linear system is singular
```

## Numbers with an uncertainty

More in the [guide](https://github.com/ricemath/ricemath-combustion/blob/main/docs/guide/numbers-with-an-uncertainty.md).

This section is for a caller who has measured inputs. A plain call does not change, and the
plain packages above stay as they are. The package `Ricemath_Combustion_Uncertain` has a function
of the same name for each function of the table below. Each input is one `Measured`
(`Value`, `Std_Dev`), in the order of the plain function.

Plain calls need no C library: the packages `Ricemath_Combustion`, `Ricemath_Combustion_Rocket_Gamma`
and `Ricemath_Combustion_Linalg` import no C function. Only the uncertain calls need it. The C library is
built from `capi/` with cargo, so Rust is needed for this part. From the root of a checkout:

```sh
cargo build --release -p ricemath-combustion-capi
gnatmake -gnat2022 -Iada/src main.adb -largs target/release/libricemath_combustion_capi.a -ldl -lpthread -lm
```

For a project file, add the same archive and libraries to the link with `gprbuild -P main.gpr -largs target/release/libricemath_combustion_capi.a -ldl -lpthread -lm`.

A complete program with one uncertain call (the file is `ada/examples/uncertain_example.adb`; save it as `main.adb`):

```ada
with Ada.Text_IO;                   use Ada.Text_IO;
with Ricemath_Combustion;           use Ricemath_Combustion;
with Ricemath_Combustion_Uncertain; use Ricemath_Combustion_Uncertain;

--  Example of docs/ada.md: one uncertain call with measured inputs.
procedure Main is
   Result : Measured_Result;
begin
   if Characteristic_Velocity
        ((1.4, 0.0), (287.0, 0.0), (3000.0, 20.0), Result).Kind
     = Success
   then
      Put_Line (Image (Result));
      Put_Line ("std dev =" & Long_Float'Image (Result.Std_Dev));
   end if;
end Main;
```

Its output (the gate checks this block):

<!-- uncertain example output -->
```text
1.35513104901334E+03 +/- 4.51710349671114E+00
std dev = 4.51710349671114E+00
```

```ada
--  plain call
Status_1 := Characteristic_Velocity (1.4, 287.0, 3000.0, C_Star);
--  uncertain call: one measured number for each input
Status_2 := Characteristic_Velocity
  ((1.4, 0.0), (287.0, 0.0), (3000.0, 20.0), Result);
Put_Line (Image (Result));
```

`Std_Dev` 0 is an exact input. The value of `Result` has the same bits as the plain result.
`Result.Gradient` holds the derivatives of the value with respect to the inputs. The optional
last argument `Corr` is a correlation matrix (identity when none is given). A `Std_Dev` that is
negative, infinite or NaN gives an error that names `std_dev`.

Read the note of each output with `Result.Note` and `Note_Text (Result)`. `Near_Limit` means that an
input is within 2 standard deviations of its limit: the result is complete, the status is
`Success`, and `Result.Input` names the input. `Unavailable` means that this output has no correct
standard deviation (a jump): `Image` shows the reason, and `Value_Of (Result)` raises
`Unavailable_Output`. The derivatives come from the C functions with the ending `_propagate`: link
the C library. Functions in scope: `Arrhenius_Rate`, `Reverse_Rate_Constant`,
`Falloff_Rate_Lindemann`, `Characteristic_Velocity`, `Thrust_Coefficient`, `Exhaust_Velocity`,
`Area_Ratio_From_Mach`, `Pressure_Ratio_From_Mach`, `Mach_From_Area_Ratio`,
`Mach_From_Shock_Pressure_Ratio`, `CJ_Detonation`, `Reflected_Shock` and `Normal_Shock` (the last
three give a `Result_Array`). Plain calls do not change.

## Release notes

- 0.1.1: the first Ada release. It holds the solver, the mixture, the equilibrium, the flame, the reaction and the rocket gamma functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-combustion/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
