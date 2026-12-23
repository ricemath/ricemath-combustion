      *> Structs of capi/include/ricemath_combustion.h (double forms).
      *> RmCombustionErrorDetail (208 bytes). Pass it BY REFERENCE.
       01 RM-ERROR-DETAIL.
          05 RM-DETAIL-CODE            BINARY-LONG.
          05 RM-DETAIL-SET             BINARY-LONG UNSIGNED.
          05 RM-DETAIL-EXPECTED        BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-FOUND           BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-INDEX           BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-EXPECTED-VALUE  COMP-2.
          05 RM-DETAIL-FOUND-VALUE     COMP-2.
          05 RM-DETAIL-FIELD           PIC X(32).
          05 RM-DETAIL-REASON          PIC X(128).
      *> RmCombustionDetonation (32 bytes).
       01 RM-DETONATION.
          05 RM-DET-MACH               COMP-2.
          05 RM-DET-P-RATIO            COMP-2.
          05 RM-DET-RHO-RATIO          COMP-2.
          05 RM-DET-T-RATIO            COMP-2.
      *> RmCombustionShock (40 bytes).
       01 RM-SHOCK.
          05 RM-SHOCK-MACH             COMP-2.
          05 RM-SHOCK-P-RATIO          COMP-2.
          05 RM-SHOCK-RHO-RATIO        COMP-2.
          05 RM-SHOCK-T-RATIO          COMP-2.
          05 RM-SHOCK-P0-RATIO         COMP-2.
      *> RmCombustionOptions (16 bytes): tol, then max_iter.
       01 RM-OPTIONS.
          05 RM-OPT-TOL                COMP-2.
          05 RM-OPT-MAX-ITER           BINARY-LONG UNSIGNED.
          05 FILLER                    PIC X(4).
      *> RmCombustionEquilibrium (24 bytes).
       01 RM-EQUILIBRIUM.
          05 RM-EQ-T                   COMP-2.
          05 RM-EQ-N-TOTAL             COMP-2.
          05 RM-EQ-ITERATIONS          BINARY-LONG UNSIGNED.
          05 FILLER                    PIC X(4).
      *> RmCombustionReflectedShock (32 bytes).
       01 RM-REFLECTED-SHOCK.
          05 RM-RSH-MACH               COMP-2.
          05 RM-RSH-P-RATIO            COMP-2.
          05 RM-RSH-RHO-RATIO          COMP-2.
          05 RM-RSH-T-RATIO            COMP-2.
      *> RmCombustionEquilibriumDerivatives (80 bytes).
       01 RM-EQUILIBRIUM-DERIVATIVES.
          05 RM-DER-EQUILIBRIUM        PIC X(24).
          05 RM-DER-CP-R               COMP-2.
          05 RM-DER-CV-R               COMP-2.
          05 RM-DER-DLNV-DLNT          COMP-2.
          05 RM-DER-DLNV-DLNP          COMP-2.
          05 RM-DER-GAMMA              COMP-2.
          05 RM-DER-GAMMA-S            COMP-2.
      *> RmCombustionCombustorState (32 bytes).
       01 RM-COMBUSTOR-STATE.
          05 RM-CST-T                  COMP-2.
          05 RM-CST-P-RATIO            COMP-2.
          05 RM-CST-VELOCITY           COMP-2.
          05 RM-CST-N-TOTAL            COMP-2.
      *> RmCombustionSystem (48 bytes): pointer and length of thermo, formula and b. The shim of
      *> cobol/shim/rm_cobol_shim.c takes it BY REFERENCE. A COBOL program cannot write the thermo
      *> callbacks, so the caller fills the pointers with a C helper.
       01 RM-SYSTEM.
          05 RM-SYS-THERMO             USAGE POINTER.
          05 RM-SYS-THERMO-LEN         BINARY-DOUBLE UNSIGNED.
          05 RM-SYS-FORMULA            USAGE POINTER.
          05 RM-SYS-FORMULA-LEN        BINARY-DOUBLE UNSIGNED.
          05 RM-SYS-B                  USAGE POINTER.
          05 RM-SYS-B-LEN              BINARY-DOUBLE UNSIGNED.
      *> RmCombustionFiniteAreaRocket (144 bytes): injector and combustor states, p_inf_ratio, then
      *> the 9 values of RmCombustionRocket.
       01 RM-FINITE-AREA-ROCKET        PIC X(144).
