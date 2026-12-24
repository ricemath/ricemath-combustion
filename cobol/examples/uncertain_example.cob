      *> Example: an Arrhenius rate with numbers that have an uncertainty. The program tests the
      *> note: t = 1000 K with std_dev 600 K is within 2 std_dev of its limit (t > 0), so the call
      *> gives status 0 and the note near_limit. Exit code 1 when a check fails.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNCERTAIN-EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY "ricemath-combustion.cpy".
       COPY "ricemath-structs.cpy".
       COPY "ricemath-uncertain.cpy".
       01 WS-STATUS BINARY-LONG.
       01 WS-HITS BINARY-LONG.
       01 WS-SHOW PIC -9.9999E+99.
       PROCEDURE DIVISION.
       MAIN.
           MOVE 1.0E10 TO RM-ARRHENIUS-RATE-U-VALUE(1)
           MOVE 0.5 TO RM-ARRHENIUS-RATE-U-VALUE(2)
           MOVE 8000 TO RM-ARRHENIUS-RATE-U-VALUE(3)
           MOVE 1000 TO RM-ARRHENIUS-RATE-U-VALUE(4)
      *> std_dev 0 is an exact input.
           MOVE 0 TO RM-ARRHENIUS-RATE-U-STD-DEV(1)
           MOVE 0 TO RM-ARRHENIUS-RATE-U-STD-DEV(2)
           MOVE 0 TO RM-ARRHENIUS-RATE-U-STD-DEV(3)
           MOVE 600 TO RM-ARRHENIUS-RATE-U-STD-DEV(4)
           CALL "rm_combustion_arrhenius_rate_propagate" USING
               BY REFERENCE RM-ARRHENIUS-RATE-U-VALUE(1)
               BY REFERENCE RM-ARRHENIUS-RATE-U-STD-DEV(1)
               BY VALUE RM-NULL-CORR
               BY REFERENCE RM-ARRHENIUS-RATE-U-OUT-VALUE(1)
               BY REFERENCE RM-ARRHENIUS-RATE-U-OUT-STD-DEV(1)
               BY REFERENCE RM-ARRHENIUS-RATE-U-OUT-NOTE(1)
               BY REFERENCE RM-ARRHENIUS-RATE-U-OUT-GRAD(1)
               BY REFERENCE RM-ERROR-DETAIL
               RETURNING WS-STATUS
           END-CALL
           MOVE RM-ARRHENIUS-RATE-U-OUT-VALUE(1) TO WS-SHOW
           DISPLAY "k = " WS-SHOW
           MOVE RM-ARRHENIUS-RATE-U-OUT-STD-DEV(1) TO WS-SHOW
           DISPLAY "std_dev = " WS-SHOW
           CALL "rm_cobol_note_text" USING
               BY VALUE RM-ARRHENIUS-RATE-U-OUT-NOTE(1)
               BY REFERENCE RM-NOTE-TEXT
               BY VALUE RM-NOTE-TEXT-LEN
           END-CALL
           DISPLAY "note: " FUNCTION TRIM(RM-NOTE-TEXT)
           MOVE 0 TO WS-HITS
           INSPECT RM-NOTE-TEXT TALLYING WS-HITS FOR ALL "near_limit"
      *> A void C call (the note text shim) leaves a value in RETURN-CODE: set it from the result only.
           MOVE 0 TO RETURN-CODE
           IF WS-STATUS NOT = 0 OR WS-HITS = 0
               DISPLAY "FAIL: expected status 0 and the note near_limit"
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
