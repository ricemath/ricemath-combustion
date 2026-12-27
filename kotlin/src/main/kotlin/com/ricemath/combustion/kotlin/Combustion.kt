// DO NOT EDIT: this file is written by tools/gen_kotlin.py from the Java sources.
// Change the Java source or the generator, then run the generator again.
package com.ricemath.combustion.kotlin

import com.ricemath.combustion.Combustion as J

/** The functions of the library. Each one calls the Java method of the same name. */
object Combustion {
    /** The kinds of property that a species function can give. */
    object Quantity {
        /** The quantity CP_R. */
        const val CP_R: Int = J.Quantity.CP_R
        /** The quantity H_RT. */
        const val H_RT: Int = J.Quantity.H_RT
        /** The quantity S_R. */
        const val S_R: Int = J.Quantity.S_R
        /** The quantity G_RT. */
        const val G_RT: Int = J.Quantity.G_RT
    }

    /**
     * Returns combined Newton equilibrium workspace length in float values.
     * /
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     */
    fun equilibriumNewtonWorkLen(elements: Long, species: Long): Long = J.equilibriumNewtonWorkLen(elements, species)

    /**
     * equilibriumNewtonWorkLen, single precision.
     * /
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     */
    fun equilibriumNewtonWorkLenF32(elements: Long, species: Long): Long = J.equilibriumNewtonWorkLenF32(elements, species)

    /**
     * Returns equilibrium derivatives workspace length in float values.
     * /
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     */
    fun equilibriumDerivativesWorkLen(elements: Long, species: Long): Long = J.equilibriumDerivativesWorkLen(elements, species)

    /**
     * equilibriumDerivativesWorkLen, single precision.
     * /
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     */
    fun equilibriumDerivativesWorkLenF32(elements: Long, species: Long): Long = J.equilibriumDerivativesWorkLenF32(elements, species)

    /**
     * Returns condensed-species equilibrium workspace length in float values.
     * /
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     */
    fun equilibriumCondensedWorkLen(elements: Long, species: Long): Long = J.equilibriumCondensedWorkLen(elements, species)

    /**
     * equilibriumCondensedWorkLen, single precision.
     * /
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     */
    fun equilibriumCondensedWorkLenF32(elements: Long, species: Long): Long = J.equilibriumCondensedWorkLenF32(elements, species)

    /**
     * Returns ion equilibrium workspace length in float values.
     * /
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     */
    fun equilibriumIonsWorkLen(elements: Long, species: Long): Long = J.equilibriumIonsWorkLen(elements, species)

    /**
     * equilibriumIonsWorkLen, single precision.
     * /
     * @param elements the count of elements
     * @param species the count of species
     * @return the length
     */
    fun equilibriumIonsWorkLenF32(elements: Long, species: Long): Long = J.equilibriumIonsWorkLenF32(elements, species)

    /**
     * Combined Newton equilibrium at fixed temperature and pressure.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumNewtonTp(system: SpeciesSystem, t: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium = J.equilibriumNewtonTp(system, t, pRatio, options, n)

    /**
     * equilibriumNewtonTp, single precision.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumNewtonTp(system: SpeciesSystemF32, t: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32 = J.equilibriumNewtonTp(system, t, pRatio, options, n)

    /**
     * Combined Newton equilibrium at fixed enthalpy and pressure.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param hR the enthalpy divided by R in K
     * @param pRatio the pressure divided by the reference pressure
     * @param tStart the start temperature in K
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumNewtonHp(system: SpeciesSystem, hR: Double, pRatio: Double, tStart: Double, options: Options, n: DoubleArray): Equilibrium = J.equilibriumNewtonHp(system, hR, pRatio, tStart, options, n)

    /**
     * equilibriumNewtonHp, single precision.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param hR the enthalpy divided by R in K
     * @param pRatio the pressure divided by the reference pressure
     * @param tStart the start temperature in K
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumNewtonHp(system: SpeciesSystemF32, hR: Float, pRatio: Float, tStart: Float, options: OptionsF32, n: FloatArray): EquilibriumF32 = J.equilibriumNewtonHp(system, hR, pRatio, tStart, options, n)

    /**
     * Combined Newton equilibrium at fixed entropy and pressure.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @param tStart the start temperature in K
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumNewtonSp(system: SpeciesSystem, sR: Double, pRatio: Double, tStart: Double, options: Options, n: DoubleArray): Equilibrium = J.equilibriumNewtonSp(system, sR, pRatio, tStart, options, n)

    /**
     * equilibriumNewtonSp, single precision.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @param tStart the start temperature in K
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumNewtonSp(system: SpeciesSystemF32, sR: Float, pRatio: Float, tStart: Float, options: OptionsF32, n: FloatArray): EquilibriumF32 = J.equilibriumNewtonSp(system, sR, pRatio, tStart, options, n)

    /**
     * Equilibrium with condensed species at fixed temperature and pressure.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param gasSpecies the count of gas species; the condensed species follow them
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumCondensedTp(system: SpeciesSystem, gasSpecies: Long, t: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium = J.equilibriumCondensedTp(system, gasSpecies, t, pRatio, options, n)

    /**
     * equilibriumCondensedTp, single precision.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param gasSpecies the count of gas species; the condensed species follow them
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumCondensedTp(system: SpeciesSystemF32, gasSpecies: Long, t: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32 = J.equilibriumCondensedTp(system, gasSpecies, t, pRatio, options, n)

    /**
     * Equilibrium with ions at fixed temperature and pressure.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param charges the charge of each species
     * @param electron the index of the electron species
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumIonsTp(system: SpeciesSystem, charges: DoubleArray, electron: Long, t: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium = J.equilibriumIonsTp(system, charges, electron, t, pRatio, options, n)

    /**
     * equilibriumIonsTp, single precision.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param charges the charge of each species
     * @param electron the index of the electron species
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumIonsTp(system: SpeciesSystemF32, charges: FloatArray, electron: Long, t: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32 = J.equilibriumIonsTp(system, charges, electron, t, pRatio, options, n)

    /**
     * Equilibrium with heat capacity, gamma and the derivatives of the state.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumDerivatives(system: SpeciesSystem, t: Double, pRatio: Double, options: Options, n: DoubleArray): EquilibriumDerivatives = J.equilibriumDerivatives(system, t, pRatio, options, n)

    /**
     * equilibriumDerivatives, single precision.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumDerivatives(system: SpeciesSystemF32, t: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumDerivativesF32 = J.equilibriumDerivatives(system, t, pRatio, options, n)

    /**
     * Equilibrium sound speed of a mixture.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param molarMass the molar mass of each species in kg per mole
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the sound speed in m per s
     */
    fun equilibriumSoundSpeed(system: SpeciesSystem, t: Double, pRatio: Double, molarMass: DoubleArray, options: Options, n: DoubleArray): Double = J.equilibriumSoundSpeed(system, t, pRatio, molarMass, options, n)

    /**
     * equilibriumSoundSpeed, single precision.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param molarMass the molar mass of each species in kg per mole
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the sound speed in m per s
     */
    fun equilibriumSoundSpeed(system: SpeciesSystemF32, t: Float, pRatio: Float, molarMass: FloatArray, options: OptionsF32, n: FloatArray): Float = J.equilibriumSoundSpeed(system, t, pRatio, molarMass, options, n)

    /**
     * Returns the version of the C library.
     * /
     * @return the version text
     */
    fun version(): String = J.version()

    /**
     * Returns equilibrium workspace length in float values.
     * /
     * @param elements the count of elements
     * @param species the count of species
     * @return the result of the call
     */
    fun equilibriumWorkLen(elements: Long, species: Long): Long = J.equilibriumWorkLen(elements, species)

    /**
     * equilibriumWorkLenF32.
     * /
     * @param elements the count of elements
     * @param species the count of species
     * @return the result of the call
     */
    fun equilibriumWorkLenF32(elements: Long, species: Long): Long = J.equilibriumWorkLenF32(elements, species)

    /**
     * Mixture heat capacity divided by R.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     */
    fun mixtureCpR(thermo: Array<Thermo>, n: DoubleArray, t: Double): Double = J.mixtureCpR(thermo, n, t)

    /**
     * mixtureCpR.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     */
    fun mixtureCpR(thermo: Array<ThermoF32>, n: FloatArray, t: Float): Float = J.mixtureCpR(thermo, n, t)

    /**
     * Mixture enthalpy divided by R.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     */
    fun mixtureHR(thermo: Array<Thermo>, n: DoubleArray, t: Double): Double = J.mixtureHR(thermo, n, t)

    /**
     * mixtureHR.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     */
    fun mixtureHR(thermo: Array<ThermoF32>, n: FloatArray, t: Float): Float = J.mixtureHR(thermo, n, t)

    /**
     * Mixture entropy divided by R.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @return the result of the call
     */
    fun mixtureSR(thermo: Array<Thermo>, n: DoubleArray, t: Double, pRatio: Double): Double = J.mixtureSR(thermo, n, t, pRatio)

    /**
     * mixtureSR.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @return the result of the call
     */
    fun mixtureSR(thermo: Array<ThermoF32>, n: FloatArray, t: Float, pRatio: Float): Float = J.mixtureSR(thermo, n, t, pRatio)

    /**
     * Temperature at fixed mixture enthalpy.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param hR the enthalpy divided by R in K
     * @return the result of the call
     */
    fun temperatureFromEnthalpy(thermo: Array<Thermo>, n: DoubleArray, hR: Double): Double = J.temperatureFromEnthalpy(thermo, n, hR)

    /**
     * temperatureFromEnthalpy.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param hR the enthalpy divided by R in K
     * @return the result of the call
     */
    fun temperatureFromEnthalpy(thermo: Array<ThermoF32>, n: FloatArray, hR: Float): Float = J.temperatureFromEnthalpy(thermo, n, hR)

    /**
     * Temperature at fixed mixture entropy.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @return the result of the call
     */
    fun temperatureFromEntropy(thermo: Array<Thermo>, n: DoubleArray, sR: Double, pRatio: Double): Double = J.temperatureFromEntropy(thermo, n, sR, pRatio)

    /**
     * temperatureFromEntropy.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @return the result of the call
     */
    fun temperatureFromEntropy(thermo: Array<ThermoF32>, n: FloatArray, sR: Float, pRatio: Float): Float = J.temperatureFromEntropy(thermo, n, sR, pRatio)

    /**
     * Equilibrium at fixed temperature and pressure.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumTp(system: SpeciesSystem, t: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium = J.equilibriumTp(system, t, pRatio, options, n)

    /**
     * equilibriumTp.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param t the temperature in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumTp(system: SpeciesSystemF32, t: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32 = J.equilibriumTp(system, t, pRatio, options, n)

    /**
     * Equilibrium at fixed enthalpy and pressure.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param hR the enthalpy divided by R in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumHp(system: SpeciesSystem, hR: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium = J.equilibriumHp(system, hR, pRatio, options, n)

    /**
     * equilibriumHp.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param hR the enthalpy divided by R in K
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumHp(system: SpeciesSystemF32, hR: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32 = J.equilibriumHp(system, hR, pRatio, options, n)

    /**
     * Equilibrium at fixed entropy and pressure.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumSp(system: SpeciesSystem, sR: Double, pRatio: Double, options: Options, n: DoubleArray): Equilibrium = J.equilibriumSp(system, sR, pRatio, options, n)

    /**
     * equilibriumSp.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param sR the entropy divided by R
     * @param pRatio the pressure divided by the reference pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun equilibriumSp(system: SpeciesSystemF32, sR: Float, pRatio: Float, options: OptionsF32, n: FloatArray): EquilibriumF32 = J.equilibriumSp(system, sR, pRatio, options, n)

    /**
     * Solves a dimensionless dense system in place; b receives the solution.
     * /
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     */
    fun solveDense(a: DoubleArray, b: DoubleArray): Unit = J.solveDense(a, b)

    /**
     * solveDense.
     * /
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     */
    fun solveDense(a: FloatArray, b: FloatArray): Unit = J.solveDense(a, b)

    /**
     * Mixture internal energy divided by R.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     */
    fun mixtureUR(thermo: Array<Thermo>, n: DoubleArray, t: Double): Double = J.mixtureUR(thermo, n, t)

    /**
     * mixtureUR.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     */
    fun mixtureUR(thermo: Array<ThermoF32>, n: FloatArray, t: Float): Float = J.mixtureUR(thermo, n, t)

    /**
     * Adiabatic flame temperature at constant pressure.
     * /
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @return the result of the call
     */
    fun flameTemperatureHp(thermo: Array<Thermo>, reactants: DoubleArray, tReactants: Double, products: DoubleArray): Double = J.flameTemperatureHp(thermo, reactants, tReactants, products)

    /**
     * flameTemperatureHp.
     * /
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @return the result of the call
     */
    fun flameTemperatureHp(thermo: Array<ThermoF32>, reactants: FloatArray, tReactants: Float, products: FloatArray): Float = J.flameTemperatureHp(thermo, reactants, tReactants, products)

    /**
     * Adiabatic flame temperature at constant volume.
     * /
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @return the result of the call
     */
    fun flameTemperatureUv(thermo: Array<Thermo>, reactants: DoubleArray, tReactants: Double, products: DoubleArray): Double = J.flameTemperatureUv(thermo, reactants, tReactants, products)

    /**
     * flameTemperatureUv.
     * /
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @return the result of the call
     */
    fun flameTemperatureUv(thermo: Array<ThermoF32>, reactants: FloatArray, tReactants: Float, products: FloatArray): Float = J.flameTemperatureUv(thermo, reactants, tReactants, products)

    /**
     * Closed-vessel explosion pressure ratio.
     * /
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @param tProducts the product temperature in K
     * @return the result of the call
     */
    fun explosionPressureRatio(reactants: DoubleArray, tReactants: Double, products: DoubleArray, tProducts: Double): Double = J.explosionPressureRatio(reactants, tReactants, products, tProducts)

    /**
     * explosionPressureRatio.
     * /
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @param tProducts the product temperature in K
     * @return the result of the call
     */
    fun explosionPressureRatio(reactants: FloatArray, tReactants: Float, products: FloatArray, tProducts: Float): Float = J.explosionPressureRatio(reactants, tReactants, products, tProducts)

    /**
     * Flame temperature at constant pressure with heat loss.
     * /
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @param heatLossR the heat loss divided by R in K
     * @return the result of the call
     */
    fun flameTemperatureHpLoss(thermo: Array<Thermo>, reactants: DoubleArray, tReactants: Double, products: DoubleArray, heatLossR: Double): Double = J.flameTemperatureHpLoss(thermo, reactants, tReactants, products, heatLossR)

    /**
     * flameTemperatureHpLoss.
     * /
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param tReactants the reactant temperature in K
     * @param products the moles of the products
     * @param heatLossR the heat loss divided by R in K
     * @return the result of the call
     */
    fun flameTemperatureHpLoss(thermo: Array<ThermoF32>, reactants: FloatArray, tReactants: Float, products: FloatArray, heatLossR: Float): Float = J.flameTemperatureHpLoss(thermo, reactants, tReactants, products, heatLossR)

    /**
     * Reactant temperature for a given flame temperature.
     * /
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param products the moles of the products
     * @param tFlame the flame temperature in K
     * @return the result of the call
     */
    fun preheatTemperatureHp(thermo: Array<Thermo>, reactants: DoubleArray, products: DoubleArray, tFlame: Double): Double = J.preheatTemperatureHp(thermo, reactants, products, tFlame)

    /**
     * preheatTemperatureHp.
     * /
     * @param thermo the species, in the order of the mixture
     * @param reactants the moles of the reactants
     * @param products the moles of the products
     * @param tFlame the flame temperature in K
     * @return the result of the call
     */
    fun preheatTemperatureHp(thermo: Array<ThermoF32>, reactants: FloatArray, products: FloatArray, tFlame: Float): Float = J.preheatTemperatureHp(thermo, reactants, products, tFlame)

    /**
     * Chapman-Jouguet detonation state.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param qRt the heat release divided by R times the start temperature
     * @return the result of the call
     */
    fun cjDetonation(gamma: Double, qRt: Double): Detonation = J.cjDetonation(gamma, qRt)

    /**
     * cjDetonation.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param qRt the heat release divided by R times the start temperature
     * @return the result of the call
     */
    fun cjDetonation(gamma: Float, qRt: Float): DetonationF32 = J.cjDetonation(gamma, qRt)

    /**
     * Element totals of a species mixture; b receives the totals.
     * /
     * @param formula the formula matrix, element by species
     * @param n the moles of each species; it receives the result
     * @param b the right side; it receives the result
     */
    fun elementTotals(formula: DoubleArray, n: DoubleArray, b: DoubleArray): Unit = J.elementTotals(formula, n, b)

    /**
     * elementTotals.
     * /
     * @param formula the formula matrix, element by species
     * @param n the moles of each species; it receives the result
     * @param b the right side; it receives the result
     */
    fun elementTotals(formula: FloatArray, n: FloatArray, b: FloatArray): Unit = J.elementTotals(formula, n, b)

    /**
     * Stoichiometric fuel-to-oxidizer ratio.
     * /
     * @param valence the valence of each element
     * @param fuel the amounts of the fuel
     * @param oxidizer the amounts of the oxidizer
     * @return the result of the call
     */
    fun stoichiometricRatio(valence: DoubleArray, fuel: DoubleArray, oxidizer: DoubleArray): Double = J.stoichiometricRatio(valence, fuel, oxidizer)

    /**
     * stoichiometricRatio.
     * /
     * @param valence the valence of each element
     * @param fuel the amounts of the fuel
     * @param oxidizer the amounts of the oxidizer
     * @return the result of the call
     */
    fun stoichiometricRatio(valence: FloatArray, fuel: FloatArray, oxidizer: FloatArray): Float = J.stoichiometricRatio(valence, fuel, oxidizer)

    /**
     * Equivalence ratio of a fuel and oxidizer mixture.
     * /
     * @param valence the valence of each element
     * @param fuel the amounts of the fuel
     * @param oxidizer the amounts of the oxidizer
     * @param ratio the stoichiometric ratio
     * @return the result of the call
     */
    fun equivalenceRatio(valence: DoubleArray, fuel: DoubleArray, oxidizer: DoubleArray, ratio: Double): Double = J.equivalenceRatio(valence, fuel, oxidizer, ratio)

    /**
     * equivalenceRatio.
     * /
     * @param valence the valence of each element
     * @param fuel the amounts of the fuel
     * @param oxidizer the amounts of the oxidizer
     * @param ratio the stoichiometric ratio
     * @return the result of the call
     */
    fun equivalenceRatio(valence: FloatArray, fuel: FloatArray, oxidizer: FloatArray, ratio: Float): Float = J.equivalenceRatio(valence, fuel, oxidizer, ratio)

    /**
     * Reaction enthalpy divided by R.
     * /
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     */
    fun reactionHR(thermo: Array<Thermo>, nu: DoubleArray, t: Double): Double = J.reactionHR(thermo, nu, t)

    /**
     * reactionHR.
     * /
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     */
    fun reactionHR(thermo: Array<ThermoF32>, nu: FloatArray, t: Float): Float = J.reactionHR(thermo, nu, t)

    /**
     * Natural logarithm of the equilibrium constant Kp.
     * /
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     */
    fun reactionLnKp(thermo: Array<Thermo>, nu: DoubleArray, t: Double): Double = J.reactionLnKp(thermo, nu, t)

    /**
     * reactionLnKp.
     * /
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     */
    fun reactionLnKp(thermo: Array<ThermoF32>, nu: FloatArray, t: Float): Float = J.reactionLnKp(thermo, nu, t)

    /**
     * Reaction entropy divided by R.
     * /
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     */
    fun reactionSR(thermo: Array<Thermo>, nu: DoubleArray, t: Double): Double = J.reactionSR(thermo, nu, t)

    /**
     * reactionSR.
     * /
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     */
    fun reactionSR(thermo: Array<ThermoF32>, nu: FloatArray, t: Float): Float = J.reactionSR(thermo, nu, t)

    /**
     * Reaction heat capacity divided by R.
     * /
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     */
    fun reactionCpR(thermo: Array<Thermo>, nu: DoubleArray, t: Double): Double = J.reactionCpR(thermo, nu, t)

    /**
     * reactionCpR.
     * /
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @return the result of the call
     */
    fun reactionCpR(thermo: Array<ThermoF32>, nu: FloatArray, t: Float): Float = J.reactionCpR(thermo, nu, t)

    /**
     * Natural logarithm of the concentration equilibrium constant Kc.
     * /
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @param pRef the reference pressure
     * @return the result of the call
     */
    fun reactionLnKc(thermo: Array<Thermo>, nu: DoubleArray, t: Double, pRef: Double): Double = J.reactionLnKc(thermo, nu, t, pRef)

    /**
     * reactionLnKc.
     * /
     * @param thermo the species, in the order of the mixture
     * @param nu the stoichiometric numbers of the species
     * @param t the temperature in K
     * @param pRef the reference pressure
     * @return the result of the call
     */
    fun reactionLnKc(thermo: Array<ThermoF32>, nu: FloatArray, t: Float, pRef: Float): Float = J.reactionLnKc(thermo, nu, t, pRef)

    /**
     * Modified Arrhenius forward rate constant.
     * /
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     * @param eaR the activation energy divided by R in K
     * @param t the temperature in K
     * @return the result of the call
     */
    fun arrheniusRate(a: Double, b: Double, eaR: Double, t: Double): Double = J.arrheniusRate(a, b, eaR, t)

    /**
     * arrheniusRate.
     * /
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     * @param eaR the activation energy divided by R in K
     * @param t the temperature in K
     * @return the result of the call
     */
    fun arrheniusRate(a: Float, b: Float, eaR: Float, t: Float): Float = J.arrheniusRate(a, b, eaR, t)

    /**
     * Reverse rate constant from the forward constant and ln Kc.
     * /
     * @param kf the forward rate constant
     * @param lnKc the natural logarithm of Kc
     * @return the result of the call
     */
    fun reverseRateConstant(kf: Double, lnKc: Double): Double = J.reverseRateConstant(kf, lnKc)

    /**
     * reverseRateConstant.
     * /
     * @param kf the forward rate constant
     * @param lnKc the natural logarithm of Kc
     * @return the result of the call
     */
    fun reverseRateConstant(kf: Float, lnKc: Float): Float = J.reverseRateConstant(kf, lnKc)

    /**
     * Net rate of progress of one reaction.
     * /
     * @param kf the forward rate constant
     * @param kr the reverse rate constant
     * @param conc the concentrations
     * @param nu the stoichiometric numbers of the species
     * @return the result of the call
     */
    fun rateOfProgress(kf: Double, kr: Double, conc: DoubleArray, nu: DoubleArray): Double = J.rateOfProgress(kf, kr, conc, nu)

    /**
     * rateOfProgress.
     * /
     * @param kf the forward rate constant
     * @param kr the reverse rate constant
     * @param conc the concentrations
     * @param nu the stoichiometric numbers of the species
     * @return the result of the call
     */
    fun rateOfProgress(kf: Float, kr: Float, conc: FloatArray, nu: FloatArray): Float = J.rateOfProgress(kf, kr, conc, nu)

    /**
     * Frozen specific-heat ratio of a mixture.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     */
    fun frozenGamma(thermo: Array<Thermo>, n: DoubleArray, t: Double): Double = J.frozenGamma(thermo, n, t)

    /**
     * frozenGamma.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param t the temperature in K
     * @return the result of the call
     */
    fun frozenGamma(thermo: Array<ThermoF32>, n: FloatArray, t: Float): Float = J.frozenGamma(thermo, n, t)

    /**
     * Frozen sound speed of a mixture.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param molarMass the molar mass of each species in kg per mole
     * @param t the temperature in K
     * @return the result of the call
     */
    fun frozenSoundSpeed(thermo: Array<Thermo>, n: DoubleArray, molarMass: DoubleArray, t: Double): Double = J.frozenSoundSpeed(thermo, n, molarMass, t)

    /**
     * frozenSoundSpeed.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param molarMass the molar mass of each species in kg per mole
     * @param t the temperature in K
     * @return the result of the call
     */
    fun frozenSoundSpeed(thermo: Array<ThermoF32>, n: FloatArray, molarMass: FloatArray, t: Float): Float = J.frozenSoundSpeed(thermo, n, molarMass, t)

    /**
     * Frozen-composition rocket performance.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param molarMass the molar mass of each species in kg per mole
     * @param tC the chamber temperature in K
     * @param pcPe the chamber pressure divided by the exit pressure
     * @return the result of the call
     */
    fun rocketFrozen(thermo: Array<Thermo>, n: DoubleArray, molarMass: DoubleArray, tC: Double, pcPe: Double): Rocket = J.rocketFrozen(thermo, n, molarMass, tC, pcPe)

    /**
     * rocketFrozen.
     * /
     * @param thermo the species, in the order of the mixture
     * @param n the moles of each species; it receives the result
     * @param molarMass the molar mass of each species in kg per mole
     * @param tC the chamber temperature in K
     * @param pcPe the chamber pressure divided by the exit pressure
     * @return the result of the call
     */
    fun rocketFrozen(thermo: Array<ThermoF32>, n: FloatArray, molarMass: FloatArray, tC: Float, pcPe: Float): RocketF32 = J.rocketFrozen(thermo, n, molarMass, tC, pcPe)

    /**
     * Characteristic velocity of a perfect gas.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param rSpecific the specific gas constant in J per kg kelvin
     * @param tC the chamber temperature in K
     * @return the result of the call
     */
    fun characteristicVelocity(gamma: Double, rSpecific: Double, tC: Double): Double = J.characteristicVelocity(gamma, rSpecific, tC)

    /**
     * characteristicVelocity.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param rSpecific the specific gas constant in J per kg kelvin
     * @param tC the chamber temperature in K
     * @return the result of the call
     */
    fun characteristicVelocity(gamma: Float, rSpecific: Float, tC: Float): Float = J.characteristicVelocity(gamma, rSpecific, tC)

    /**
     * Thrust coefficient of a perfect gas.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param pePc the exit pressure divided by the chamber pressure
     * @param paPc the ambient pressure divided by the chamber pressure
     * @param areaRatio the area ratio
     * @return the result of the call
     */
    fun thrustCoefficient(gamma: Double, pePc: Double, paPc: Double, areaRatio: Double): Double = J.thrustCoefficient(gamma, pePc, paPc, areaRatio)

    /**
     * thrustCoefficient.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param pePc the exit pressure divided by the chamber pressure
     * @param paPc the ambient pressure divided by the chamber pressure
     * @param areaRatio the area ratio
     * @return the result of the call
     */
    fun thrustCoefficient(gamma: Float, pePc: Float, paPc: Float, areaRatio: Float): Float = J.thrustCoefficient(gamma, pePc, paPc, areaRatio)

    /**
     * Exhaust velocity of a perfect gas.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param rSpecific the specific gas constant in J per kg kelvin
     * @param tC the chamber temperature in K
     * @param pePc the exit pressure divided by the chamber pressure
     * @return the result of the call
     */
    fun exhaustVelocity(gamma: Double, rSpecific: Double, tC: Double, pePc: Double): Double = J.exhaustVelocity(gamma, rSpecific, tC, pePc)

    /**
     * exhaustVelocity.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param rSpecific the specific gas constant in J per kg kelvin
     * @param tC the chamber temperature in K
     * @param pePc the exit pressure divided by the chamber pressure
     * @return the result of the call
     */
    fun exhaustVelocity(gamma: Float, rSpecific: Float, tC: Float, pePc: Float): Float = J.exhaustVelocity(gamma, rSpecific, tC, pePc)

    /**
     * Area ratio at a Mach number.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     */
    fun areaRatioFromMach(gamma: Double, mach: Double): Double = J.areaRatioFromMach(gamma, mach)

    /**
     * areaRatioFromMach.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     */
    fun areaRatioFromMach(gamma: Float, mach: Float): Float = J.areaRatioFromMach(gamma, mach)

    /**
     * Pressure ratio at a Mach number.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     */
    fun pressureRatioFromMach(gamma: Double, mach: Double): Double = J.pressureRatioFromMach(gamma, mach)

    /**
     * pressureRatioFromMach.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     */
    fun pressureRatioFromMach(gamma: Float, mach: Float): Float = J.pressureRatioFromMach(gamma, mach)

    /**
     * Mach number at an area ratio; supersonic is 0 or 1.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param areaRatio the area ratio
     * @param supersonic true for the supersonic branch
     * @return the result of the call
     */
    fun machFromAreaRatio(gamma: Double, areaRatio: Double, supersonic: Boolean): Double = J.machFromAreaRatio(gamma, areaRatio, supersonic)

    /**
     * machFromAreaRatio.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param areaRatio the area ratio
     * @param supersonic true for the supersonic branch
     * @return the result of the call
     */
    fun machFromAreaRatio(gamma: Float, areaRatio: Float, supersonic: Boolean): Float = J.machFromAreaRatio(gamma, areaRatio, supersonic)

    /**
     * Normal-shock state across a shock.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     */
    fun normalShock(gamma: Double, mach: Double): Shock = J.normalShock(gamma, mach)

    /**
     * normalShock.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param mach the Mach number
     * @return the result of the call
     */
    fun normalShock(gamma: Float, mach: Float): ShockF32 = J.normalShock(gamma, mach)

    /**
     * Upstream Mach number from the shock pressure ratio.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param p2P1 the shock pressure ratio
     * @return the result of the call
     */
    fun machFromShockPressureRatio(gamma: Double, p2P1: Double): Double = J.machFromShockPressureRatio(gamma, p2P1)

    /**
     * machFromShockPressureRatio.
     * /
     * @param gamma the specific-heat ratio, above 1
     * @param p2P1 the shock pressure ratio
     * @return the result of the call
     */
    fun machFromShockPressureRatio(gamma: Float, p2P1: Float): Float = J.machFromShockPressureRatio(gamma, p2P1)

    /**
     * Shifting-equilibrium rocket performance.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param molarMass the molar mass of each species in kg per mole
     * @param hR the enthalpy divided by R in K
     * @param pcRatio the chamber pressure divided by the reference pressure
     * @param pcPe the chamber pressure divided by the exit pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun rocketShifting(system: SpeciesSystem, molarMass: DoubleArray, hR: Double, pcRatio: Double, pcPe: Double, options: Options, n: DoubleArray): Rocket = J.rocketShifting(system, molarMass, hR, pcRatio, pcPe, options, n)

    /**
     * rocketShifting.
     * /
     * @param system the species, the formula matrix and the element totals
     * @param molarMass the molar mass of each species in kg per mole
     * @param hR the enthalpy divided by R in K
     * @param pcRatio the chamber pressure divided by the reference pressure
     * @param pcPe the chamber pressure divided by the exit pressure
     * @param options the tolerance and the iteration limit
     * @param n the moles of each species; it receives the result
     * @return the result of the call
     */
    fun rocketShifting(system: SpeciesSystemF32, molarMass: FloatArray, hR: Float, pcRatio: Float, pcPe: Float, options: OptionsF32, n: FloatArray): RocketF32 = J.rocketShifting(system, molarMass, hR, pcRatio, pcPe, options, n)

    /**
     * Lindemann falloff rate constant.
     * /
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @return the result of the call
     */
    fun falloffRateLindemann(k0: Double, kinf: Double, m: Double): Double = J.falloffRateLindemann(k0, kinf, m)

    /**
     * falloffRateLindemann.
     * /
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @return the result of the call
     */
    fun falloffRateLindemann(k0: Float, kinf: Float, m: Float): Float = J.falloffRateLindemann(k0, kinf, m)

    /**
     * Troe falloff rate constant; has_t2 is 0 or 1 and t2 is read only when 1.
     * /
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @param t the temperature in K
     * @param a the matrix, row by row; it is overwritten
     * @param t3 the value of t3
     * @param t1 the value of t1
     * @param t2 the value of t2
     * @return the result of the call
     * The argument `t2` is optional: when it is null, the library default is used.
     */
    fun falloffRateTroe(k0: Double, kinf: Double, m: Double, t: Double, a: Double, t3: Double, t1: Double, t2: Double? = null): Double =
        if (t2 == null) J.falloffRateTroe(k0, kinf, m, t, a, t3, t1) else J.falloffRateTroe(k0, kinf, m, t, a, t3, t1, t2)

    /**
     * falloffRateTroe.
     * /
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @param t the temperature in K
     * @param a the matrix, row by row; it is overwritten
     * @param t3 the value of t3
     * @param t1 the value of t1
     * @param t2 the value of t2
     * @return the result of the call
     * The argument `t2` is optional: when it is null, the library default is used.
     */
    fun falloffRateTroe(k0: Float, kinf: Float, m: Float, t: Float, a: Float, t3: Float, t1: Float, t2: Float? = null): Float =
        if (t2 == null) J.falloffRateTroe(k0, kinf, m, t, a, t3, t1) else J.falloffRateTroe(k0, kinf, m, t, a, t3, t1, t2)

    /**
     * SRI falloff rate constant.
     * /
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @param t the temperature in K
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     * @param c the value of c
     * @param d the value of d
     * @param e the value of e
     * @return the result of the call
     */
    fun falloffRateSri(k0: Double, kinf: Double, m: Double, t: Double, a: Double, b: Double, c: Double, d: Double, e: Double): Double = J.falloffRateSri(k0, kinf, m, t, a, b, c, d, e)

    /**
     * falloffRateSri.
     * /
     * @param k0 the low-pressure rate constant
     * @param kinf the high-pressure rate constant
     * @param m the collision partner concentration
     * @param t the temperature in K
     * @param a the matrix, row by row; it is overwritten
     * @param b the right side; it receives the result
     * @param c the value of c
     * @param d the value of d
     * @param e the value of e
     * @return the result of the call
     */
    fun falloffRateSri(k0: Float, kinf: Float, m: Float, t: Float, a: Float, b: Float, c: Float, d: Float, e: Float): Float = J.falloffRateSri(k0, kinf, m, t, a, b, c, d, e)

    /**
     * Closed-end reflection for finite gamma above one and incident Mach at least one.
     * /
     * @param gamma specific-heat ratio
     * @param mach incident Mach number
     * @return reflected Mach and pressure, density, temperature jumps
     */
    fun reflectedShock(gamma: Double, mach: Double): ReflectedShock = J.reflectedShock(gamma, mach)

    /**
     * Equilibrium finite-area combustor and nozzle.
     * /
     * @param system species and element totals
     * @param molarMass masses in kg/mol
     * @param hR enthalpy divided by R in mol K
     * @param pinjRatio injector/reference pressure, positive
     * @param pinjPe injector/exit pressure, above one
     * @param acAt combustor/throat area, at least one
     * @param nInjector output composition, one slot per species
     * @param nCombustor output composition, one slot per species
     * @param nExit output composition, one slot per species
     * @return station states and nozzle performance
     */
    fun rocketFiniteArea(system: SpeciesSystem, molarMass: DoubleArray, hR: Double, pinjRatio: Double, pinjPe: Double, acAt: Double, nInjector: DoubleArray, nCombustor: DoubleArray, nExit: DoubleArray): FiniteAreaRocket = J.rocketFiniteArea(system, molarMass, hR, pinjRatio, pinjPe, acAt, nInjector, nCombustor, nExit)

    /**
     * Equilibrium finite-area combustor and nozzle.
     * /
     * @param system species and element totals
     * @param molarMass masses in kg/mol
     * @param hR enthalpy divided by R in mol K
     * @param pinjRatio injector/reference pressure, positive
     * @param pinjPe injector/exit pressure, above one
     * @param acAt combustor/throat area, at least one
     * @param options equilibrium tolerance and iteration limit
     * @param nInjector output composition, one slot per species
     * @param nCombustor output composition, one slot per species
     * @param nExit output composition, one slot per species
     * @return station states and nozzle performance
     */
    fun rocketFiniteAreaWithOptions(system: SpeciesSystem, molarMass: DoubleArray, hR: Double, pinjRatio: Double, pinjPe: Double, acAt: Double, options: Options, nInjector: DoubleArray, nCombustor: DoubleArray, nExit: DoubleArray): FiniteAreaRocket = J.rocketFiniteAreaWithOptions(system, molarMass, hR, pinjRatio, pinjPe, acAt, options, nInjector, nCombustor, nExit)

    /**
     * Closed-end reflection for finite gamma above one and incident Mach at least one.
     * /
     * @param gamma specific-heat ratio
     * @param mach incident Mach number
     * @return reflected Mach and pressure, density, temperature jumps
     */
    fun reflectedShock(gamma: Float, mach: Float): ReflectedShockF32 = J.reflectedShock(gamma, mach)

    /**
     * Equilibrium finite-area combustor and nozzle.
     * /
     * @param system species and element totals
     * @param molarMass masses in kg/mol
     * @param hR enthalpy divided by R in mol K
     * @param pinjRatio injector/reference pressure, positive
     * @param pinjPe injector/exit pressure, above one
     * @param acAt combustor/throat area, at least one
     * @param nInjector output composition, one slot per species
     * @param nCombustor output composition, one slot per species
     * @param nExit output composition, one slot per species
     * @return station states and nozzle performance
     */
    fun rocketFiniteArea(system: SpeciesSystemF32, molarMass: FloatArray, hR: Float, pinjRatio: Float, pinjPe: Float, acAt: Float, nInjector: FloatArray, nCombustor: FloatArray, nExit: FloatArray): FiniteAreaRocketF32 = J.rocketFiniteArea(system, molarMass, hR, pinjRatio, pinjPe, acAt, nInjector, nCombustor, nExit)

    /**
     * Equilibrium finite-area combustor and nozzle.
     * /
     * @param system species and element totals
     * @param molarMass masses in kg/mol
     * @param hR enthalpy divided by R in mol K
     * @param pinjRatio injector/reference pressure, positive
     * @param pinjPe injector/exit pressure, above one
     * @param acAt combustor/throat area, at least one
     * @param options equilibrium tolerance and iteration limit
     * @param nInjector output composition, one slot per species
     * @param nCombustor output composition, one slot per species
     * @param nExit output composition, one slot per species
     * @return station states and nozzle performance
     */
    fun rocketFiniteAreaWithOptions(system: SpeciesSystemF32, molarMass: FloatArray, hR: Float, pinjRatio: Float, pinjPe: Float, acAt: Float, options: OptionsF32, nInjector: FloatArray, nCombustor: FloatArray, nExit: FloatArray): FiniteAreaRocketF32 = J.rocketFiniteAreaWithOptions(system, molarMass, hR, pinjRatio, pinjPe, acAt, options, nInjector, nCombustor, nExit)

    /**
     * arrheniusRate with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun arrheniusRatePropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.arrheniusRatePropagate(value, stdDev, corr)

    /**
     * arrheniusRate with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param a the measured a
     * @param b the measured b
     * @param eaR the measured ea_r
     * @param t the measured t
     * @return the result with its standard deviation and gradient
     */
    fun arrheniusRate(a: Measured, b: Measured, eaR: Measured, t: Measured): Uncertain = J.arrheniusRate(a, b, eaR, t)

    /**
     * reverseRateConstant with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun reverseRateConstantPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.reverseRateConstantPropagate(value, stdDev, corr)

    /**
     * reverseRateConstant with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param kf the measured kf
     * @param lnKc the measured ln_kc
     * @return the result with its standard deviation and gradient
     */
    fun reverseRateConstant(kf: Measured, lnKc: Measured): Uncertain = J.reverseRateConstant(kf, lnKc)

    /**
     * falloffRateLindemann with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun falloffRateLindemannPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.falloffRateLindemannPropagate(value, stdDev, corr)

    /**
     * falloffRateLindemann with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param k0 the measured k0
     * @param kinf the measured kinf
     * @param m the measured m
     * @return the result with its standard deviation and gradient
     */
    fun falloffRateLindemann(k0: Measured, kinf: Measured, m: Measured): Uncertain = J.falloffRateLindemann(k0, kinf, m)

    /**
     * characteristicVelocity with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun characteristicVelocityPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.characteristicVelocityPropagate(value, stdDev, corr)

    /**
     * characteristicVelocity with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param gamma the measured gamma
     * @param rSpecific the measured r_specific
     * @param tC the measured t_c
     * @return the result with its standard deviation and gradient
     */
    fun characteristicVelocity(gamma: Measured, rSpecific: Measured, tC: Measured): Uncertain = J.characteristicVelocity(gamma, rSpecific, tC)

    /**
     * thrustCoefficient with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun thrustCoefficientPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.thrustCoefficientPropagate(value, stdDev, corr)

    /**
     * thrustCoefficient with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param gamma the measured gamma
     * @param pePc the measured pe_pc
     * @param paPc the measured pa_pc
     * @param areaRatio the measured area_ratio
     * @return the result with its standard deviation and gradient
     */
    fun thrustCoefficient(gamma: Measured, pePc: Measured, paPc: Measured, areaRatio: Measured): Uncertain = J.thrustCoefficient(gamma, pePc, paPc, areaRatio)

    /**
     * exhaustVelocity with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun exhaustVelocityPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.exhaustVelocityPropagate(value, stdDev, corr)

    /**
     * exhaustVelocity with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param gamma the measured gamma
     * @param rSpecific the measured r_specific
     * @param tC the measured t_c
     * @param pePc the measured pe_pc
     * @return the result with its standard deviation and gradient
     */
    fun exhaustVelocity(gamma: Measured, rSpecific: Measured, tC: Measured, pePc: Measured): Uncertain = J.exhaustVelocity(gamma, rSpecific, tC, pePc)

    /**
     * areaRatioFromMach with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun areaRatioFromMachPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.areaRatioFromMachPropagate(value, stdDev, corr)

    /**
     * areaRatioFromMach with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param gamma the measured gamma
     * @param mach the measured mach
     * @return the result with its standard deviation and gradient
     */
    fun areaRatioFromMach(gamma: Measured, mach: Measured): Uncertain = J.areaRatioFromMach(gamma, mach)

    /**
     * pressureRatioFromMach with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun pressureRatioFromMachPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.pressureRatioFromMachPropagate(value, stdDev, corr)

    /**
     * pressureRatioFromMach with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param gamma the measured gamma
     * @param mach the measured mach
     * @return the result with its standard deviation and gradient
     */
    fun pressureRatioFromMach(gamma: Measured, mach: Measured): Uncertain = J.pressureRatioFromMach(gamma, mach)

    /**
     * machFromAreaRatio with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @param supersonic true for the supersonic branch
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun machFromAreaRatioPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null, supersonic: Boolean): Array<Uncertain> = J.machFromAreaRatioPropagate(value, stdDev, corr, supersonic)

    /**
     * machFromAreaRatio with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param gamma the measured gamma
     * @param areaRatio the measured area_ratio
     * @param supersonic true for the supersonic branch
     * @return the result with its standard deviation and gradient
     */
    fun machFromAreaRatio(gamma: Measured, areaRatio: Measured, supersonic: Boolean): Uncertain = J.machFromAreaRatio(gamma, areaRatio, supersonic)

    /**
     * machFromShockPressureRatio with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun machFromShockPressureRatioPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.machFromShockPressureRatioPropagate(value, stdDev, corr)

    /**
     * machFromShockPressureRatio with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param gamma the measured gamma
     * @param p2P1 the measured p2_p1
     * @return the result with its standard deviation and gradient
     */
    fun machFromShockPressureRatio(gamma: Measured, p2P1: Measured): Uncertain = J.machFromShockPressureRatio(gamma, p2P1)

    /**
     * cjDetonation with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun cjDetonationPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.cjDetonationPropagate(value, stdDev, corr)

    /**
     * cjDetonation with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param gamma the measured gamma
     * @param qRt the measured q_rt
     * @return the result with its standard deviation and gradient
     */
    fun cjDetonation(gamma: Measured, qRt: Measured): DetonationU = J.cjDetonation(gamma, qRt)

    /**
     * reflectedShock with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun reflectedShockPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.reflectedShockPropagate(value, stdDev, corr)

    /**
     * reflectedShock with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param gamma the measured gamma
     * @param mach the measured mach
     * @return the result with its standard deviation and gradient
     */
    fun reflectedShock(gamma: Measured, mach: Measured): ReflectedShockU = J.reflectedShock(gamma, mach)

    /**
     * normalShock with arrays: the values and standard deviations in the order of the plain function, and an
     * optional correlation matrix (null for the identity).
     * /
     * @param value the input values
     * @param stdDev the standard deviations
     * @param corr the correlation matrix, or null
     * @return the outputs, each with its value, standard deviation and gradient
     */
    fun normalShockPropagate(value: DoubleArray, stdDev: DoubleArray, corr: Array<DoubleArray>? = null): Array<Uncertain> = J.normalShockPropagate(value, stdDev, corr)

    /**
     * normalShock with measured numbers (value and standard deviation of each input, in the order of the plain
     * function). The value of the result has the bits of the plain result.
     * /
     * @param gamma the measured gamma
     * @param mach the measured mach
     * @return the result with its standard deviation and gradient
     */
    fun normalShock(gamma: Measured, mach: Measured): ShockU = J.normalShock(gamma, mach)
}
