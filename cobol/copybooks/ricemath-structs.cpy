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
