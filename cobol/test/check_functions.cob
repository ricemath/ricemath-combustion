      *> Checks reflected_shock against the reference file tests/data/reflected_shock.tsv at the
      *> bound of the Rust test (32 eps scale), then checks bad input (NaN gamma, Mach below one).
      *> The other later functions take a struct by value (RmCombustionSystem); COBOL cannot pass it.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECK-FUNCTIONS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REFFILE ASSIGN TO DYNAMIC PATHV
               ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS FS.
       DATA DIVISION.
       FILE SECTION.
       FD REFFILE.
       01 ROW                       PIC X(8192).
       WORKING-STORAGE SECTION.
       COPY "ricemath-combustion.cpy".
       COPY "ricemath-structs.cpy".
       01 PATHV                     PIC X(256).
       01 FS                        PIC XX.
       01 TAB                       PIC X VALUE X"09".
       01 F-NAME                    PIC X(32).
       01 F-GAMMA                   PIC X(8192).
       01 F-MACH                    PIC X(8192).
       01 F-ORACLE                  PIC X(8192).
       01 F-SCALE                   PIC X(8192).
       01 TXT                       PIC X(8192).
       01 STATUS-V                  BINARY-LONG.
       01 GAMMA-D                   COMP-2.
       01 MACH-D                    COMP-2.
       01 NAN-D                     COMP-2.
       01 NAN-B REDEFINES NAN-D     PIC X(8).
       01 WANT-D                    COMP-2 OCCURS 4.
       01 SCALE-D                   COMP-2 OCCURS 4.
       01 GOT-D                     COMP-2 OCCURS 4.
       01 EPS-D                     COMP-2 VALUE 2.220446049250313E-16.
       01 DIFF-D                    COMP-2.
       01 BOUND-D                   COMP-2.
       01 J                         BINARY-LONG.
       01 ROWS-N                    BINARY-LONG VALUE 0.
       01 SZ-4                      BINARY-DOUBLE UNSIGNED VALUE 4.
       01 SZ-1                      BINARY-DOUBLE UNSIGNED VALUE 1.
       01 VEC-A                     COMP-2 OCCURS 4.
       01 VEC-B                     COMP-2 OCCURS 4.
       01 VEC-C                     COMP-2 OCCURS 4.
       01 VEC-M                     COMP-2 OCCURS 4.
       01 VEC-W                     COMP-2 OCCURS 4.
       01 SPEED-D                   COMP-2.
       01 ZERO-D                    COMP-2 VALUE 0.
       01 ONE-D                     COMP-2 VALUE 1.
       01 TEMP-D                    COMP-2 VALUE 300.
       01 BAD                       BINARY-LONG VALUE 0.
       01 PTR                       BINARY-LONG.
       01 WORD                      PIC X(200).
       01 TOK                       PIC X(64).
       01 EPOS                      BINARY-LONG.
       01 K                         BINARY-LONG.

       PROCEDURE DIVISION.
       MAIN.
           MOVE "tests/data/reflected_shock.tsv" TO PATHV
           OPEN INPUT REFFILE
           IF FS NOT = "00"
               MOVE "../tests/data/reflected_shock.tsv" TO PATHV
               OPEN INPUT REFFILE
           END-IF
           IF FS NOT = "00"
               DISPLAY "cannot open tests/data/reflected_shock.tsv"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM UNTIL 1 = 0
               READ REFFILE AT END EXIT PERFORM END-READ
               IF ROW(1:15) = "reflected_shock"
                   PERFORM CHECK-ROW
               END-IF
           END-PERFORM
           CLOSE REFFILE
           IF ROWS-N = 0
               DISPLAY "FAIL no reflected_shock row was read"
               ADD 1 TO BAD
           END-IF
           PERFORM CHECK-ERRORS
           PERFORM CHECK-SHIM-ERRORS
           DISPLAY "checked " ROWS-N " rows, " BAD " failures"
           IF BAD NOT = 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       CHECK-ROW.
           UNSTRING ROW DELIMITED BY TAB INTO
               F-NAME F-GAMMA F-MACH F-ORACLE F-SCALE
           MOVE F-GAMMA TO WORD
           PERFORM SHORTEN
           COMPUTE GAMMA-D = FUNCTION NUMVAL-F(TOK)
           MOVE F-MACH TO WORD
           PERFORM SHORTEN
           COMPUTE MACH-D = FUNCTION NUMVAL-F(TOK)
           MOVE 1 TO PTR
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 4
               UNSTRING F-ORACLE DELIMITED BY "," INTO WORD
                   WITH POINTER PTR
               PERFORM SHORTEN
               COMPUTE WANT-D(J) = FUNCTION NUMVAL-F(TOK)
           END-PERFORM
           MOVE 1 TO PTR
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 4
               UNSTRING F-SCALE DELIMITED BY "," INTO WORD
                   WITH POINTER PTR
               PERFORM SHORTEN
               COMPUTE SCALE-D(J) = FUNCTION NUMVAL-F(TOK)
           END-PERFORM
           CALL "rm_combustion_reflected_shock" USING
               BY VALUE GAMMA-D BY VALUE MACH-D
               BY REFERENCE RM-REFLECTED-SHOCK
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           ADD 1 TO ROWS-N
           IF STATUS-V NOT = RM-COMBUSTION-OK
               DISPLAY "FAIL reflected_shock returned a status"
               ADD 1 TO BAD
               EXIT PARAGRAPH
           END-IF
           MOVE RM-RSH-MACH TO GOT-D(1)
           MOVE RM-RSH-P-RATIO TO GOT-D(2)
           MOVE RM-RSH-RHO-RATIO TO GOT-D(3)
           MOVE RM-RSH-T-RATIO TO GOT-D(4)
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 4
               COMPUTE DIFF-D = FUNCTION ABS(GOT-D(J) - WANT-D(J))
               COMPUTE BOUND-D = 32 * EPS-D * SCALE-D(J)
               IF DIFF-D > BOUND-D
                   DISPLAY "FAIL reflected_shock differs " J " " GAMMA-D " " MACH-D " " GOT-D(J) " " WANT-D(J) " " SCALE-D(J)
                   ADD 1 TO BAD
                   EXIT PERFORM
               END-IF
           END-PERFORM.

      *> Keep 20 characters of the mantissa and the whole exponent, for NUMVAL-F.
       SHORTEN.
           INSPECT WORD CONVERTING "e" TO "E"
           MOVE 0 TO EPOS
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 200
               IF WORD(K:1) = "e" OR WORD(K:1) = "E"
                   MOVE K TO EPOS
                   EXIT PERFORM
               END-IF
           END-PERFORM
           MOVE SPACES TO TOK
           IF EPOS > 21
               STRING WORD(1:20) WORD(EPOS:) DELIMITED BY SIZE INTO TOK
           ELSE
               MOVE WORD(1:24) TO TOK
           END-IF.

       CHECK-ERRORS.
           MOVE LOW-VALUES TO NAN-B
           MOVE X"F8" TO NAN-B(7:1)
           MOVE X"7F" TO NAN-B(8:1)
           MOVE 2.0 TO MACH-D
           CALL "rm_combustion_reflected_shock" USING
               BY VALUE NAN-D BY VALUE MACH-D
               BY REFERENCE RM-REFLECTED-SHOCK
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF FUNCTION MOD(STATUS-V, 256) NOT = RM-COMBUSTION-INVALID-INPUT
               DISPLAY "FAIL NaN gamma is not InvalidInput"
               ADD 1 TO BAD
           END-IF
           MOVE 1.4 TO GAMMA-D
           MOVE 0.5 TO MACH-D
           CALL "rm_combustion_reflected_shock" USING
               BY VALUE GAMMA-D BY VALUE MACH-D
               BY REFERENCE RM-REFLECTED-SHOCK
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = RM-COMBUSTION-OK
               DISPLAY "FAIL Mach below one is accepted"
               ADD 1 TO BAD
           END-IF
           ADD 2 TO ROWS-N.

      *> Given an empty system, each of the nine shim functions answers a status, and the run goes on.
       CHECK-SHIM-ERRORS.
           MOVE LOW-VALUES TO RM-SYSTEM
           MOVE 0 TO RM-OPT-MAX-ITER
           MOVE 1.0E-10 TO RM-OPT-TOL
           MOVE 50 TO RM-OPT-MAX-ITER
           MOVE 0 TO VEC-A(1) VEC-A(2) VEC-A(3) VEC-A(4)
           MOVE 1 TO VEC-B(1) VEC-B(2) VEC-B(3) VEC-B(4)
           MOVE 0 TO VEC-C(1) VEC-C(2) VEC-C(3) VEC-C(4)
           MOVE 0.028 TO VEC-M(1) VEC-M(2) VEC-M(3) VEC-M(4)
           MOVE 0 TO VEC-W(1) VEC-W(2) VEC-W(3) VEC-W(4)
           CALL "rm_cobol_equilibrium_newton_tp" USING
               BY REFERENCE RM-SYSTEM
               BY VALUE TEMP-D
               BY VALUE ONE-D
               BY REFERENCE RM-OPTIONS
               BY REFERENCE VEC-A(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-W(1)
               BY VALUE SZ-4
               BY REFERENCE RM-EQUILIBRIUM
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = RM-COMBUSTION-OK
               DISPLAY "FAIL equilibrium_newton_tp accepts an empty system"
               ADD 1 TO BAD
           END-IF
           CALL "rm_cobol_equilibrium_newton_hp" USING
               BY REFERENCE RM-SYSTEM
               BY VALUE ZERO-D
               BY VALUE ONE-D
               BY VALUE TEMP-D
               BY REFERENCE RM-OPTIONS
               BY REFERENCE VEC-A(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-W(1)
               BY VALUE SZ-4
               BY REFERENCE RM-EQUILIBRIUM
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = RM-COMBUSTION-OK
               DISPLAY "FAIL equilibrium_newton_hp accepts an empty system"
               ADD 1 TO BAD
           END-IF
           CALL "rm_cobol_equilibrium_newton_sp" USING
               BY REFERENCE RM-SYSTEM
               BY VALUE ZERO-D
               BY VALUE ONE-D
               BY VALUE TEMP-D
               BY REFERENCE RM-OPTIONS
               BY REFERENCE VEC-A(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-W(1)
               BY VALUE SZ-4
               BY REFERENCE RM-EQUILIBRIUM
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = RM-COMBUSTION-OK
               DISPLAY "FAIL equilibrium_newton_sp accepts an empty system"
               ADD 1 TO BAD
           END-IF
           CALL "rm_cobol_equilibrium_derivatives" USING
               BY REFERENCE RM-SYSTEM
               BY VALUE TEMP-D
               BY VALUE ONE-D
               BY REFERENCE RM-OPTIONS
               BY REFERENCE VEC-A(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-W(1)
               BY VALUE SZ-4
               BY REFERENCE RM-EQUILIBRIUM-DERIVATIVES
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = RM-COMBUSTION-OK
               DISPLAY "FAIL equilibrium_derivatives accepts an empty system"
               ADD 1 TO BAD
           END-IF
           CALL "rm_cobol_equilibrium_sound_speed" USING
               BY REFERENCE RM-SYSTEM
               BY VALUE TEMP-D
               BY VALUE ONE-D
               BY REFERENCE VEC-B(1)
               BY VALUE SZ-4
               BY REFERENCE RM-OPTIONS
               BY REFERENCE VEC-A(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-W(1)
               BY VALUE SZ-4
               BY REFERENCE SPEED-D
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = RM-COMBUSTION-OK
               DISPLAY "FAIL equilibrium_sound_speed accepts an empty system"
               ADD 1 TO BAD
           END-IF
           CALL "rm_cobol_equilibrium_condensed_tp" USING
               BY REFERENCE RM-SYSTEM
               BY VALUE SZ-1
               BY VALUE TEMP-D
               BY VALUE ONE-D
               BY REFERENCE RM-OPTIONS
               BY REFERENCE VEC-A(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-W(1)
               BY VALUE SZ-4
               BY REFERENCE RM-EQUILIBRIUM
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = RM-COMBUSTION-OK
               DISPLAY "FAIL equilibrium_condensed_tp accepts an empty system"
               ADD 1 TO BAD
           END-IF
           CALL "rm_cobol_equilibrium_ions_tp" USING
               BY REFERENCE RM-SYSTEM
               BY REFERENCE VEC-C(1)
               BY VALUE SZ-4
               BY VALUE SZ-1
               BY VALUE TEMP-D
               BY VALUE ONE-D
               BY REFERENCE RM-OPTIONS
               BY REFERENCE VEC-A(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-W(1)
               BY VALUE SZ-4
               BY REFERENCE RM-EQUILIBRIUM
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = RM-COMBUSTION-OK
               DISPLAY "FAIL equilibrium_ions_tp accepts an empty system"
               ADD 1 TO BAD
           END-IF
           CALL "rm_cobol_rocket_finite_area" USING
               BY REFERENCE RM-SYSTEM
               BY REFERENCE VEC-M(1)
               BY VALUE SZ-4
               BY VALUE ZERO-D
               BY VALUE ONE-D
               BY VALUE ONE-D
               BY VALUE ONE-D
               BY REFERENCE VEC-A(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-B(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-C(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-W(1)
               BY VALUE SZ-4
               BY REFERENCE RM-FINITE-AREA-ROCKET
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = RM-COMBUSTION-OK
               DISPLAY "FAIL rocket_finite_area accepts an empty system"
               ADD 1 TO BAD
           END-IF
           CALL "rm_cobol_rocket_finite_area_with_options" USING
               BY REFERENCE RM-SYSTEM
               BY REFERENCE VEC-M(1)
               BY VALUE SZ-4
               BY VALUE ZERO-D
               BY VALUE ONE-D
               BY VALUE ONE-D
               BY VALUE ONE-D
               BY REFERENCE RM-OPTIONS
               BY REFERENCE VEC-A(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-B(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-C(1)
               BY VALUE SZ-4
               BY REFERENCE VEC-W(1)
               BY VALUE SZ-4
               BY REFERENCE RM-FINITE-AREA-ROCKET
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = RM-COMBUSTION-OK
               DISPLAY "FAIL rocket_finite_area_with_options accepts an empty system"
               ADD 1 TO BAD
           END-IF
           ADD 9 TO ROWS-N.
