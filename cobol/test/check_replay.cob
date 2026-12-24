      *> Replays the R lines of the fixture results file
      *> (RICEMATH_COMBUSTION_RESULTS) through the COBOL calls for every
      *> function whose inputs are plain numbers and arrays, and compares
      *> the status, the result bits and the name of the failing field.
      *> Then it checks that bad input returns a status.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CHECK-REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RESULTS ASSIGN TO DYNAMIC PATHV
               ORGANIZATION LINE SEQUENTIAL FILE STATUS FS.
       DATA DIVISION.
       FILE SECTION.
       FD RESULTS.
       01 ROW                       PIC X(65536).
       WORKING-STORAGE SECTION.
       COPY "ricemath-combustion.cpy".
       COPY "ricemath-structs.cpy".
       01 PATHV                     PIC X(1024).
       01 FS                        PIC XX.
       01 TAB                       PIC X VALUE X"09".
       01 F-TAG                     PIC X(8).
       01 F-TYPE                    PIC X(8).
       01 F-FUNC                    PIC X(64).
       01 F-ID                      PIC X(64).
       01 F-IN                      PIC X(40000).
       01 F-WANT                    PIC X(40000).
       01 F-EXPECT                  PIC X(8).
       01 F-FIELD                   PIC X(64).
       01 LST                       PIC X(40000).
       01 LB-TABLE.
          05 LB                     PIC X(8) OCCURS 4096.
       01 LN                        BINARY-LONG.
       01 PTR                       BINARY-LONG.
       01 TOK                       PIC X(40).
       01 CHR                        PIC X.
       01 HV                        BINARY-LONG.
       01 HI                        BINARY-LONG.
       01 BV                        BINARY-LONG.
       01 K                         BINARY-LONG.
       01 J                         BINARY-LONG.
       01 XT.
          05 XB                     PIC X(8) OCCURS 4096.
       01 XR REDEFINES XT.
          05 XV                     COMP-2 OCCURS 4096.
       01 WT.
          05 WB                     PIC X(8) OCCURS 4096.
       01 NX                        BINARY-LONG.
       01 NW                        BINARY-LONG.
       01 OUT-AREA.
          05 OB                     PIC X(8) OCCURS 12.
       01 OUT-R REDEFINES OUT-AREA.
          05 OV                     COMP-2 OCCURS 12.
       01 STATUS-V                  BINARY-LONG.
       01 KIND                      BINARY-LONG.
       01 EXPECT                    BINARY-LONG.
       01 M                         BINARY-LONG.
       01 N                         BINARY-LONG.
       01 LA                        BINARY-LONG.
       01 LB-LEN                    BINARY-LONG.
       01 SIZE-N                    BINARY-DOUBLE UNSIGNED.
       01 SIZE-A                    BINARY-DOUBLE UNSIGNED.
       01 SIZE-B                    BINARY-DOUBLE UNSIGNED.
       01 SUP                       BINARY-LONG.
       01 SIZE-C                    BINARY-DOUBLE UNSIGNED.
       01 O2                        BINARY-LONG.
       01 O3                        BINARY-LONG.
       01 FIELD-TXT                 PIC X(32).
       01 ROWS-N                    BINARY-LONG VALUE 0.
       01 BAD                       BINARY-LONG VALUE 0.
       01 SEEN-TABLE.
          05 SEEN                   BINARY-LONG OCCURS 16 VALUE 0.
       01 NAMES-TABLE.
          05 FILLER PIC X(32) VALUE "arrhenius_rate".
          05 FILLER PIC X(32) VALUE "reverse_rate_constant".
          05 FILLER PIC X(32) VALUE "rate_of_progress".
          05 FILLER PIC X(32) VALUE "cj_detonation".
          05 FILLER PIC X(32) VALUE "characteristic_velocity".
          05 FILLER PIC X(32) VALUE "thrust_coefficient".
          05 FILLER PIC X(32) VALUE "exhaust_velocity".
          05 FILLER PIC X(32) VALUE "area_ratio_from_mach".
          05 FILLER PIC X(32) VALUE "pressure_ratio_from_mach".
          05 FILLER PIC X(32) VALUE "mach_from_area_ratio".
          05 FILLER PIC X(32) VALUE "normal_shock".
          05 FILLER PIC X(32) VALUE "mach_from_shock_pressure_ratio".
          05 FILLER PIC X(32) VALUE "solve_dense".
          05 FILLER PIC X(32) VALUE "element_totals".
          05 FILLER PIC X(32) VALUE "stoichiometric_ratio".
          05 FILLER PIC X(32) VALUE "equivalence_ratio".
       01 NAMES REDEFINES NAMES-TABLE.
          05 NAME-ENTRY             PIC X(32) OCCURS 16.
       01 NAN-HEX                   PIC X(16) VALUE "7ff8000000000000".
       01 ONE-D                     COMP-2.
       01 TWO-D                     COMP-2.
       01 NEG-D                     COMP-2.
       01 ZERO-D                    COMP-2.
       01 NAN-D                     COMP-2.
       01 NAN-B REDEFINES NAN-D     PIC X(8).
       01 OUT-D                     COMP-2.
       01 ONE-N                     BINARY-DOUBLE UNSIGNED VALUE 1.
       01 CPTR                      USAGE POINTER.
       01 CTEXT                     PIC X(64) BASED.

       PROCEDURE DIVISION.
       MAIN.
           ACCEPT PATHV FROM ENVIRONMENT "RICEMATH_COMBUSTION_RESULTS"
           IF PATHV = SPACES
               ACCEPT PATHV FROM COMMAND-LINE
           END-IF
           IF PATHV = SPACES
               DISPLAY "RICEMATH_COMBUSTION_RESULTS is not set"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           OPEN INPUT RESULTS
           IF FS NOT = "00"
               DISPLAY "cannot open " FUNCTION TRIM(PATHV)
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM UNTIL 1 = 0
               READ RESULTS
                   AT END EXIT PERFORM
               END-READ
               IF ROW(1:1) = "R" AND ROW(2:1) = TAB
                   PERFORM REPLAY-ROW
               END-IF
           END-PERFORM
           CLOSE RESULTS
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 16
               IF SEEN(K) = 0
                   DISPLAY "no row replayed for "
                       FUNCTION TRIM(NAME-ENTRY(K))
                   ADD 1 TO BAD
               END-IF
           END-PERFORM
           PERFORM CHECK-ERRORS
           DISPLAY "replayed " ROWS-N " rows, " BAD " failures"
           IF BAD NOT = 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       FAIL-ROW.
           ADD 1 TO BAD
           IF BAD <= 10
               DISPLAY "FAIL " FUNCTION TRIM(F-FUNC) " "
                   FUNCTION TRIM(F-ID) ": " FUNCTION TRIM(FIELD-TXT)
           END-IF.

      *> Split LST at commas into LB (8 bytes, little endian); LN is
      *> the count. The text "-" is an empty list.
       PARSE-LIST.
           MOVE 0 TO LN
           MOVE LOW-VALUES TO LB-TABLE
           IF LST(1:1) = "-" AND LST(2:1) = SPACE
               EXIT PARAGRAPH
           END-IF
           MOVE 1 TO PTR
           PERFORM UNTIL PTR > 40000 OR LST(PTR:1) = SPACE
               MOVE SPACES TO TOK
               UNSTRING LST DELIMITED BY "," OR SPACE
                   INTO TOK WITH POINTER PTR
               END-UNSTRING
               ADD 1 TO LN
               PERFORM HEX-TOKEN
           END-PERFORM.

       HEX-TOKEN.
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 8
               MOVE TOK(2 * K - 1:1) TO CHR
               PERFORM HEX-DIGIT
               MOVE HV TO HI
               MOVE TOK(2 * K:1) TO CHR
               PERFORM HEX-DIGIT
               COMPUTE BV = HI * 16 + HV
               MOVE FUNCTION CHAR(BV + 1) TO LB(LN)(9 - K:1)
           END-PERFORM.

       HEX-DIGIT.
           IF CHR >= "0" AND CHR <= "9"
               COMPUTE HV = FUNCTION ORD(CHR) - FUNCTION ORD("0")
           ELSE
               COMPUTE HV = FUNCTION ORD(CHR) - FUNCTION ORD("a") + 10
           END-IF.

       REPLAY-ROW.
           UNSTRING ROW DELIMITED BY TAB INTO
               F-TAG F-TYPE F-FUNC F-ID F-IN F-WANT F-EXPECT F-FIELD
           END-UNSTRING
           IF F-TYPE NOT = "f64"
               EXIT PARAGRAPH
           END-IF
           MOVE F-IN TO LST
           PERFORM PARSE-LIST
           MOVE LB-TABLE TO XT
           MOVE LN TO NX
           MOVE F-WANT TO LST
           PERFORM PARSE-LIST
           MOVE LB-TABLE TO WT
           MOVE LN TO NW
           MOVE FUNCTION NUMVAL(F-EXPECT) TO EXPECT
           MOVE LOW-VALUES TO OUT-AREA
           MOVE 0 TO KIND M
           MOVE -1 TO STATUS-V
           EVALUATE FUNCTION TRIM(F-FUNC)
           WHEN "arrhenius_rate"
               MOVE 1 TO KIND M
               CALL "rm_combustion_arrhenius_rate" USING
                   BY VALUE XV(1) BY VALUE XV(2) BY VALUE XV(3)
                   BY VALUE XV(4) BY REFERENCE OV(1)
                   BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "reverse_rate_constant"
               MOVE 2 TO KIND
               MOVE 1 TO M
               CALL "rm_combustion_reverse_rate_constant" USING
                   BY VALUE XV(1) BY VALUE XV(2)
                   BY REFERENCE OV(1) BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "rate_of_progress"
      *> row layout: kf, kr, n, conc(1:n), nu(1:n)
               MOVE 3 TO KIND
               MOVE 1 TO M
               COMPUTE N = XV(3)
               IF N > (NX - 3) / 2
                   COMPUTE N = (NX - 3) / 2
               END-IF
               IF N < 0
                   MOVE 0 TO N
               END-IF
               MOVE N TO SIZE-N
               CALL "rm_combustion_rate_of_progress" USING
                   BY VALUE XV(1) BY VALUE XV(2)
                   BY REFERENCE XV(4) BY VALUE SIZE-N
                   BY REFERENCE XV(4 + N) BY VALUE SIZE-N
                   BY REFERENCE OV(1) BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "cj_detonation"
               MOVE 4 TO KIND
               MOVE 4 TO M
               CALL "rm_combustion_cj_detonation" USING
                   BY VALUE XV(1) BY VALUE XV(2)
                   BY REFERENCE RM-DETONATION
                   BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
               MOVE RM-DETONATION TO OUT-AREA(1:32)
           WHEN "characteristic_velocity"
               MOVE 5 TO KIND
               MOVE 1 TO M
               CALL "rm_combustion_characteristic_velocity" USING
                   BY VALUE XV(1) BY VALUE XV(2) BY VALUE XV(3)
                   BY REFERENCE OV(1) BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "thrust_coefficient"
               MOVE 6 TO KIND
               MOVE 1 TO M
               CALL "rm_combustion_thrust_coefficient" USING
                   BY VALUE XV(1) BY VALUE XV(2) BY VALUE XV(3)
                   BY VALUE XV(4)
                   BY REFERENCE OV(1) BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "exhaust_velocity"
               MOVE 7 TO KIND
               MOVE 1 TO M
               CALL "rm_combustion_exhaust_velocity" USING
                   BY VALUE XV(1) BY VALUE XV(2) BY VALUE XV(3)
                   BY VALUE XV(4)
                   BY REFERENCE OV(1) BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "area_ratio_from_mach"
               MOVE 8 TO KIND
               MOVE 1 TO M
               CALL "rm_combustion_area_ratio_from_mach" USING
                   BY VALUE XV(1) BY VALUE XV(2)
                   BY REFERENCE OV(1) BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "pressure_ratio_from_mach"
               MOVE 9 TO KIND
               MOVE 1 TO M
               CALL "rm_combustion_pressure_ratio_from_mach" USING
                   BY VALUE XV(1) BY VALUE XV(2)
                   BY REFERENCE OV(1) BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "mach_from_area_ratio"
               MOVE 10 TO KIND
               MOVE 1 TO M
               COMPUTE SUP = XV(3)
               CALL "rm_combustion_mach_from_area_ratio" USING
                   BY VALUE XV(1) BY VALUE XV(2) BY VALUE SUP
                   BY REFERENCE OV(1) BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "normal_shock"
               MOVE 11 TO KIND
               MOVE 5 TO M
               CALL "rm_combustion_normal_shock" USING
                   BY VALUE XV(1) BY VALUE XV(2)
                   BY REFERENCE RM-SHOCK
                   BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
               MOVE RM-SHOCK TO OUT-AREA(1:40)
           WHEN "mach_from_shock_pressure_ratio"
               MOVE 12 TO KIND
               MOVE 1 TO M
               CALL "rm_combustion_mach_from_shock_pressure_ratio"
                   USING BY VALUE XV(1) BY VALUE XV(2)
                   BY REFERENCE OV(1) BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "solve_dense"
      *> row layout: n, len(a), a(1:la), b(...); a and b are solved in
      *> place, so the result is a followed by b.
               MOVE 13 TO KIND
               COMPUTE N = XV(1)
               COMPUTE LA = XV(2)
               IF LA < 0
                   MOVE 0 TO LA
               END-IF
               COMPUTE LB-LEN = NX - 2 - LA
               IF LB-LEN < 0
                   MOVE 0 TO LB-LEN
               END-IF
               MOVE N TO SIZE-N
               MOVE LA TO SIZE-A
               MOVE LB-LEN TO SIZE-B
               COMPUTE M = N * N + N
               CALL "rm_combustion_solve_dense" USING
                   BY VALUE SIZE-N BY REFERENCE XV(3) BY VALUE SIZE-A
                   BY REFERENCE XV(3 + LA) BY VALUE SIZE-B
                   BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
               IF STATUS-V = 0 AND LA = N * N AND LB-LEN = N
                   PERFORM VARYING J FROM 1 BY 1 UNTIL J > N * N
                       MOVE XB(2 + J) TO LB(J)
                   END-PERFORM
                   PERFORM VARYING J FROM 1 BY 1 UNTIL J > N
                       MOVE XB(2 + LA + J) TO LB(N * N + J)
                   END-PERFORM
                   MOVE LB-TABLE TO XT
               END-IF
           WHEN "element_totals"
      *> row layout: len(formula), formula, len(n), n, b (b is written, one slot for each element)
               MOVE 14 TO KIND
               COMPUTE LA = XV(1)
               COMPUTE N = XV(2 + LA)
               COMPUTE LB-LEN = NX - 2 - LA - N
               IF LB-LEN > 12
                   MOVE 12 TO LB-LEN
               END-IF
               MOVE LB-LEN TO M
               MOVE LA TO SIZE-A
               MOVE N TO SIZE-N
               MOVE LB-LEN TO SIZE-B
               CALL "rm_combustion_element_totals" USING
                   BY REFERENCE XV(2) BY VALUE SIZE-A
                   BY REFERENCE XV(3 + LA) BY VALUE SIZE-N
                   BY REFERENCE OV(1) BY VALUE SIZE-B
                   BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "stoichiometric_ratio"
      *> row layout: len(valence), valence, len(fuel), fuel, oxidizer (the rest)
               MOVE 15 TO KIND
               MOVE 1 TO M
               COMPUTE LA = XV(1)
               COMPUTE N = XV(2 + LA)
               COMPUTE LB-LEN = NX - 2 - LA - N
               MOVE LA TO SIZE-A
               MOVE N TO SIZE-N
               MOVE LB-LEN TO SIZE-B
               CALL "rm_combustion_stoichiometric_ratio" USING
                   BY REFERENCE XV(2) BY VALUE SIZE-A
                   BY REFERENCE XV(3 + LA) BY VALUE SIZE-N
                   BY REFERENCE XV(3 + LA + N) BY VALUE SIZE-B
                   BY REFERENCE OV(1) BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN "equivalence_ratio"
      *> row layout: len(valence), valence, len(fuel), fuel, len(oxidizer), oxidizer, ratio
               MOVE 16 TO KIND
               MOVE 1 TO M
               COMPUTE LA = XV(1)
               COMPUTE N = XV(2 + LA)
               COMPUTE O2 = XV(3 + LA + N)
               COMPUTE O3 = 4 + LA + N + O2
               MOVE LA TO SIZE-A
               MOVE N TO SIZE-N
               MOVE O2 TO SIZE-B
               CALL "rm_combustion_equivalence_ratio" USING
                   BY REFERENCE XV(2) BY VALUE SIZE-A
                   BY REFERENCE XV(3 + LA) BY VALUE SIZE-N
                   BY REFERENCE XV(4 + LA + N) BY VALUE SIZE-B
                   BY VALUE XV(O3)
                   BY REFERENCE OV(1) BY REFERENCE RM-ERROR-DETAIL
                   RETURNING STATUS-V
           WHEN OTHER
               EXIT PARAGRAPH
           END-EVALUATE
           ADD 1 TO ROWS-N
           ADD 1 TO SEEN(KIND)
           MOVE FUNCTION MOD(STATUS-V, 256) TO K
           IF K NOT = EXPECT
               MOVE "status differs" TO FIELD-TXT
               PERFORM FAIL-ROW
               EXIT PARAGRAPH
           END-IF
           IF EXPECT NOT = 0
               MOVE RM-DETAIL-FIELD TO FIELD-TXT
               INSPECT FIELD-TXT REPLACING ALL X"00" BY SPACE
               IF FUNCTION TRIM(F-FIELD) NOT = "-" AND
                  FUNCTION TRIM(F-FIELD) NOT = FUNCTION TRIM(FIELD-TXT)
                   MOVE "error field differs" TO FIELD-TXT
                   PERFORM FAIL-ROW
               END-IF
               EXIT PARAGRAPH
           END-IF
           IF NW NOT = M
               MOVE "result length differs" TO FIELD-TXT
               PERFORM FAIL-ROW
               EXIT PARAGRAPH
           END-IF
           IF KIND = 13
               PERFORM VARYING J FROM 1 BY 1 UNTIL J > M
                   IF LB(J) NOT = WB(J)
                       MOVE "result bits differ" TO FIELD-TXT
                       PERFORM FAIL-ROW
                       EXIT PERFORM
                   END-IF
               END-PERFORM
           ELSE
               PERFORM VARYING J FROM 1 BY 1 UNTIL J > M
                   IF OB(J) NOT = WB(J)
                       MOVE "result bits differ" TO FIELD-TXT
                       PERFORM FAIL-ROW
                       EXIT PERFORM
                   END-IF
               END-PERFORM
           END-IF.

      *> Bad input must come back as a status with the process running.
       CHECK-ERRORS.
           MOVE 1.4 TO ONE-D
           MOVE 2.0 TO TWO-D
           MOVE -1.0 TO NEG-D
           MOVE 0 TO ZERO-D
           MOVE 4.0 TO OUT-D
           MOVE LOW-VALUES TO NAN-B
           MOVE X"F8" TO NAN-B(7:1)
           MOVE X"7F" TO NAN-B(8:1)
           CALL "rm_combustion_area_ratio_from_mach" USING
               BY VALUE NAN-D BY VALUE TWO-D
               BY REFERENCE OUT-D BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF FUNCTION MOD(STATUS-V, 256) NOT = RM-COMBUSTION-INVALID-INPUT
               MOVE "NaN gamma is not InvalidInput" TO FIELD-TXT
               PERFORM FAIL-ERR
           END-IF
           CALL "rm_combustion_thrust_coefficient" USING
               BY VALUE ONE-D BY VALUE NEG-D BY VALUE ZERO-D
               BY VALUE OUT-D
               BY REFERENCE OUT-D BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF STATUS-V = RM-COMBUSTION-OK
               MOVE "negative pressure ratio is accepted" TO FIELD-TXT
               PERFORM FAIL-ERR
           END-IF
           MOVE 1.0 TO OUT-D
           CALL "rm_combustion_solve_dense" USING
               BY VALUE ONE-N BY REFERENCE ZERO-D BY VALUE ONE-N
               BY REFERENCE OUT-D BY VALUE ONE-N
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING STATUS-V
           IF FUNCTION MOD(STATUS-V, 256) NOT = RM-COMBUSTION-SINGULAR
               MOVE "zero matrix is not Singular" TO FIELD-TXT
               PERFORM FAIL-ERR
           END-IF
           CALL "rm_combustion_error_kind_name" USING
               BY VALUE STATUS-V RETURNING CPTR
           SET ADDRESS OF CTEXT TO CPTR
           IF CTEXT(1:1) = SPACE OR CTEXT(1:1) = X"00"
               MOVE "error kind name is empty" TO FIELD-TXT
               PERFORM FAIL-ERR
           END-IF
           CALL "rm_combustion_version" RETURNING CPTR
           SET ADDRESS OF CTEXT TO CPTR
           IF CTEXT(1:1) = SPACE OR CTEXT(1:1) = X"00"
               MOVE "version is empty" TO FIELD-TXT
               PERFORM FAIL-ERR
           END-IF
           ADD 5 TO ROWS-N.

       FAIL-ERR.
           ADD 1 TO BAD
           DISPLAY "FAIL " FUNCTION TRIM(FIELD-TXT).
