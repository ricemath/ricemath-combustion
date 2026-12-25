      *> One example for each group of functions of the page cobol/README.md.
      *> The script cobol/run_tests.sh runs it and compares the lines with the page.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FUNCTION-EXAMPLES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath-combustion.cpy".
       COPY "ricemath-structs.cpy".
       01 STATUS-V                  BINARY-LONG.
       01 GAMMA-D                   COMP-2 VALUE 1.4.
       01 MACH-D                    COMP-2 VALUE 2.0.
       01 Q-RT-D                    COMP-2 VALUE 10.0.
       01 P-RATIO-D                 COMP-2 VALUE 4.5.
       01 R-SPEC-D                  COMP-2 VALUE 287.0.
       01 T-C-D                     COMP-2 VALUE 3000.0.
       01 PE-PC-D                   COMP-2 VALUE 0.05.
       01 PA-PC-D                   COMP-2 VALUE 0.0.
       01 AREA-D                    COMP-2 VALUE 1.6875.
       01 KF-D                      COMP-2 VALUE 2.0.
       01 LN-KC-D                   COMP-2 VALUE 0.6931471805599453.
       01 KR-D                      COMP-2.
       01 RATE-D                    COMP-2.
       01 RESULT-D                  COMP-2.
       01 SUPERSONIC                BINARY-LONG VALUE 1.
       01 CONC                      COMP-2 OCCURS 2.
       01 NU                        COMP-2 OCCURS 2.
       01 SZ-2                      BINARY-DOUBLE UNSIGNED VALUE 2.
       01 SZ-4                      BINARY-DOUBLE UNSIGNED VALUE 4.
       01 MAT-A                     COMP-2 OCCURS 4.
       01 VEC-B                     COMP-2 OCCURS 2.
       01 SHOWN                     PIC -(7)9.9999.
       01 LABEL-X                   PIC X(40).

       PROCEDURE DIVISION.
       MAIN.
           CALL "rm_combustion_normal_shock" USING BY VALUE GAMMA-D
               BY VALUE MACH-D BY REFERENCE RM-SHOCK BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "normal shock, Mach behind:" TO LABEL-X
           MOVE RM-SHOCK-MACH TO RESULT-D
           PERFORM SHOW
           MOVE "normal shock, pressure ratio:" TO LABEL-X
           MOVE RM-SHOCK-P-RATIO TO RESULT-D
           PERFORM SHOW
           CALL "rm_combustion_cj_detonation" USING BY VALUE GAMMA-D
               BY VALUE Q-RT-D BY REFERENCE RM-DETONATION BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "CJ detonation Mach:" TO LABEL-X
           MOVE RM-DET-MACH TO RESULT-D
           PERFORM SHOW
           CALL "rm_combustion_mach_from_shock_pressure_ratio" USING
               BY VALUE GAMMA-D BY VALUE P-RATIO-D BY REFERENCE RESULT-D
               BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V
           MOVE "Mach from pressure ratio 4.5:" TO LABEL-X
           PERFORM SHOW
           CALL "rm_combustion_area_ratio_from_mach" USING BY VALUE GAMMA-D
               BY VALUE MACH-D BY REFERENCE RESULT-D BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "area ratio at Mach 2:" TO LABEL-X
           PERFORM SHOW
           CALL "rm_combustion_pressure_ratio_from_mach" USING BY VALUE GAMMA-D
               BY VALUE MACH-D BY REFERENCE RESULT-D BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "pressure ratio at Mach 2:" TO LABEL-X
           PERFORM SHOW
           CALL "rm_combustion_mach_from_area_ratio" USING BY VALUE GAMMA-D
               BY VALUE AREA-D BY VALUE SUPERSONIC BY REFERENCE RESULT-D
               BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V
           MOVE "Mach at area ratio 1.6875:" TO LABEL-X
           PERFORM SHOW
           CALL "rm_combustion_characteristic_velocity" USING BY VALUE GAMMA-D
               BY VALUE R-SPEC-D BY VALUE T-C-D BY REFERENCE RESULT-D
               BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V
           MOVE "characteristic velocity:" TO LABEL-X
           PERFORM SHOW
           CALL "rm_combustion_thrust_coefficient" USING BY VALUE GAMMA-D
               BY VALUE PE-PC-D BY VALUE PA-PC-D BY VALUE AREA-D
               BY REFERENCE RESULT-D BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "thrust coefficient:" TO LABEL-X
           PERFORM SHOW
           CALL "rm_combustion_exhaust_velocity" USING BY VALUE GAMMA-D
               BY VALUE R-SPEC-D BY VALUE T-C-D BY VALUE PE-PC-D
               BY REFERENCE RESULT-D BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "exhaust velocity:" TO LABEL-X
           PERFORM SHOW
           CALL "rm_combustion_reverse_rate_constant" USING BY VALUE KF-D
               BY VALUE LN-KC-D BY REFERENCE KR-D BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           MOVE "reverse rate constant:" TO LABEL-X
           MOVE KR-D TO RESULT-D
           PERFORM SHOW
           MOVE 3.0 TO CONC(1)
           MOVE 1.0 TO CONC(2)
           MOVE -1.0 TO NU(1)
           MOVE 1.0 TO NU(2)
           CALL "rm_combustion_rate_of_progress" USING BY VALUE KF-D
               BY VALUE KR-D BY REFERENCE CONC(1) BY VALUE SZ-2
               BY REFERENCE NU(1) BY VALUE SZ-2 BY REFERENCE RATE-D
               BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V
           MOVE "rate of progress:" TO LABEL-X
           MOVE RATE-D TO RESULT-D
           PERFORM SHOW
           MOVE 2.0 TO MAT-A(1)
           MOVE 1.0 TO MAT-A(2)
           MOVE 1.0 TO MAT-A(3)
           MOVE 3.0 TO MAT-A(4)
           MOVE 3.0 TO VEC-B(1)
           MOVE 5.0 TO VEC-B(2)
           CALL "rm_combustion_solve_dense" USING BY VALUE SZ-2
               BY REFERENCE MAT-A(1) BY VALUE SZ-4 BY REFERENCE VEC-B(1)
               BY VALUE SZ-2 BY REFERENCE RM-ERROR-DETAIL RETURNING STATUS-V
           MOVE "solve dense, x1:" TO LABEL-X
           MOVE VEC-B(1) TO RESULT-D
           PERFORM SHOW
           MOVE "solve dense, x2:" TO LABEL-X
           MOVE VEC-B(2) TO RESULT-D
           PERFORM SHOW
           STOP RUN.

       SHOW.
           IF STATUS-V NOT = 0
               DISPLAY FUNCTION TRIM(LABEL-X) " status " STATUS-V
           ELSE
               COMPUTE SHOWN ROUNDED = RESULT-D
               DISPLAY FUNCTION TRIM(LABEL-X) " " FUNCTION TRIM(SHOWN)
           END-IF.
