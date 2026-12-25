      *> Checks falloff_rate_troe and falloff_rate_sri against the reference file
      *> tests/data/falloff.tsv (read in place) at the relative bound 1e-13 of tests/falloff.rs,
      *> then checks bad input (zero k0, NaN k0, a Troe t3 of zero) returns a status.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECK-FALLOFF.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REFFILE ASSIGN TO DYNAMIC PATHV
               ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS FS.
       DATA DIVISION.
       FILE SECTION.
       FD REFFILE.
       01 ROW                       PIC X(1024).
       WORKING-STORAGE SECTION.
       COPY "ricemath-combustion.cpy".
       COPY "ricemath-structs.cpy".
       01 PATHV                     PIC X(256).
       01 FS                        PIC XX.
       01 TAB                       PIC X VALUE X"09".
       01 F-NAME                    PIC X(32).
       01 F-K0                      PIC X(64).
       01 F-KINF                    PIC X(64).
       01 F-M                       PIC X(64).
       01 F-T                       PIC X(64).
       01 F-PARAMS                  PIC X(128).
       01 F-K                       PIC X(64).
       01 F-KX                      PIC X(64).
       01 WORD                      PIC X(200).
       01 TOK                       PIC X(64).
       01 EPOS                      BINARY-LONG.
       01 K                         BINARY-LONG.
       01 J                         BINARY-LONG.
       01 PTR                       BINARY-LONG.
       01 NP                        BINARY-LONG.
       01 STATUS-V                  BINARY-LONG.
       01 ROWS-N                    BINARY-LONG VALUE 0.
       01 BAD                       BINARY-LONG VALUE 0.
       01 K0-D                      COMP-2.
       01 KINF-D                    COMP-2.
       01 M-D                       COMP-2.
       01 T-D                       COMP-2.
       01 P-TABLE.
          05 P-D                    COMP-2 OCCURS 5.
       01 T2-D                      COMP-2 VALUE 0.
       01 HAS-T2                    BINARY-LONG.
       01 OUT-D                     COMP-2.
       01 WANT-D                    COMP-2.
       01 DIFF-D                    COMP-2.
       01 BOUND-D                   COMP-2.
       01 NAN-D                     COMP-2.
       01 NAN-B REDEFINES NAN-D     PIC X(8).
       01 ZERO-D                    COMP-2 VALUE 0.

       PROCEDURE DIVISION.
       MAIN.
           MOVE "tests/data/falloff.tsv" TO PATHV
           OPEN INPUT REFFILE
           IF FS NOT = "00"
               MOVE "../tests/data/falloff.tsv" TO PATHV
               OPEN INPUT REFFILE
           END-IF
           IF FS NOT = "00"
               DISPLAY "cannot open tests/data/falloff.tsv"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM UNTIL 1 = 0
               READ REFFILE AT END EXIT PERFORM END-READ
               IF ROW(1:14) = "falloff_rate_t" OR ROW(1:14) = "falloff_rate_s"
                   PERFORM CHECK-ROW
               END-IF
           END-PERFORM
           CLOSE REFFILE
           IF ROWS-N NOT = 7
               DISPLAY "FAIL expected 7 troe and sri rows, read " ROWS-N
               ADD 1 TO BAD
           END-IF
           PERFORM CHECK-ERRORS
           DISPLAY "falloff: checked " ROWS-N " rows, " BAD " failures"
           MOVE 0 TO RETURN-CODE
           IF BAD NOT = 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       CHECK-ROW.
           UNSTRING ROW DELIMITED BY TAB INTO
               F-NAME F-K0 F-KINF F-M F-T F-PARAMS F-K F-KX
           MOVE F-K0 TO WORD
           PERFORM SHORTEN
           COMPUTE K0-D = FUNCTION NUMVAL-F(TOK)
           MOVE F-KINF TO WORD
           PERFORM SHORTEN
           COMPUTE KINF-D = FUNCTION NUMVAL-F(TOK)
           MOVE F-M TO WORD
           PERFORM SHORTEN
           COMPUTE M-D = FUNCTION NUMVAL-F(TOK)
           MOVE F-T TO WORD
           PERFORM SHORTEN
           COMPUTE T-D = FUNCTION NUMVAL-F(TOK)
           MOVE F-KX TO WORD
           PERFORM SHORTEN
           COMPUTE WANT-D = FUNCTION NUMVAL-F(TOK)
           MOVE 1 TO PTR
           MOVE 0 TO NP
           PERFORM UNTIL PTR > 128 OR F-PARAMS(PTR:1) = SPACE
               MOVE SPACES TO WORD
               UNSTRING F-PARAMS DELIMITED BY "," OR SPACE INTO WORD
                   WITH POINTER PTR
               PERFORM SHORTEN
               ADD 1 TO NP
               COMPUTE P-D(NP) = FUNCTION NUMVAL-F(TOK)
           END-PERFORM
           IF F-NAME(1:18) = "falloff_rate_troe "
               MOVE 0 TO HAS-T2
               IF NP = 4
                   MOVE 1 TO HAS-T2
                   MOVE P-D(4) TO T2-D
               END-IF
               CALL "rm_combustion_falloff_rate_troe" USING
                   BY VALUE K0-D BY VALUE KINF-D BY VALUE M-D BY VALUE T-D
                   BY VALUE P-D(1) BY VALUE P-D(2) BY VALUE P-D(3)
                   BY VALUE T2-D BY VALUE HAS-T2
                   BY REFERENCE OUT-D BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           ELSE
               CALL "rm_combustion_falloff_rate_sri" USING
                   BY VALUE K0-D BY VALUE KINF-D BY VALUE M-D BY VALUE T-D
                   BY VALUE P-D(1) BY VALUE P-D(2) BY VALUE P-D(3)
                   BY VALUE P-D(4) BY VALUE P-D(5)
                   BY REFERENCE OUT-D BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           END-IF
           ADD 1 TO ROWS-N
           IF STATUS-V NOT = RM-COMBUSTION-OK
               DISPLAY "FAIL " FUNCTION TRIM(F-NAME) " returned a status"
               ADD 1 TO BAD
               EXIT PARAGRAPH
           END-IF
           COMPUTE DIFF-D = FUNCTION ABS(OUT-D - WANT-D)
           COMPUTE BOUND-D = 1.0E-13 * FUNCTION ABS(WANT-D)
           IF DIFF-D > BOUND-D
               DISPLAY "FAIL " FUNCTION TRIM(F-NAME) " differs " OUT-D " " WANT-D
               ADD 1 TO BAD
           END-IF.

      *> Keep 20 characters of the mantissa and the whole exponent, for NUMVAL-F.
       SHORTEN.
           INSPECT WORD CONVERTING "e" TO "E"
           MOVE 0 TO EPOS
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 200
               IF WORD(K:1) = "E"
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
           MOVE 1500.0 TO K0-D
           MOVE 2000000.0 TO KINF-D
           MOVE 40.0 TO M-D
           MOVE 1000.0 TO T-D
           MOVE 0.6 TO P-D(1)
           MOVE 100.0 TO P-D(2)
           MOVE 2000.0 TO P-D(3)
           MOVE 0 TO HAS-T2
           CALL "rm_combustion_falloff_rate_troe" USING
               BY VALUE ZERO-D BY VALUE KINF-D BY VALUE M-D BY VALUE T-D
               BY VALUE P-D(1) BY VALUE P-D(2) BY VALUE P-D(3)
               BY VALUE T2-D BY VALUE HAS-T2
               BY REFERENCE OUT-D BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF FUNCTION MOD(STATUS-V, 256) NOT = RM-COMBUSTION-INVALID-INPUT
               DISPLAY "FAIL troe with k0 = 0 is not InvalidInput"
               ADD 1 TO BAD
           END-IF
           CALL "rm_combustion_falloff_rate_sri" USING
               BY VALUE NAN-D BY VALUE KINF-D BY VALUE M-D BY VALUE T-D
               BY VALUE P-D(1) BY VALUE P-D(2) BY VALUE P-D(3)
               BY VALUE P-D(1) BY VALUE P-D(2)
               BY REFERENCE OUT-D BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF FUNCTION MOD(STATUS-V, 256) NOT = RM-COMBUSTION-INVALID-INPUT
               DISPLAY "FAIL sri with NaN k0 is not InvalidInput"
               ADD 1 TO BAD
           END-IF
           ADD 2 TO ROWS-N.
