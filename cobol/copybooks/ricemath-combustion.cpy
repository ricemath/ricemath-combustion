      *> Constants of capi/include/ricemath_combustion.h.
      *> Status codes: the low byte of a status is the kind; the higher
      *> bits are the 1-based position of the argument that was refused.
       78 RM-COMBUSTION-OK               VALUE 0.
       78 RM-COMBUSTION-INVALID-INPUT    VALUE 1.
       78 RM-COMBUSTION-OUT-OF-RANGE     VALUE 2.
       78 RM-COMBUSTION-NO-SOLUTION      VALUE 3.
       78 RM-COMBUSTION-NO-CONVERGENCE   VALUE 4.
       78 RM-COMBUSTION-SINGULAR         VALUE 5.
       78 RM-COMBUSTION-NULL-POINTER     VALUE 6.
       78 RM-COMBUSTION-PANIC            VALUE 7.
       78 RM-COMBUSTION-UNKNOWN-ERROR    VALUE 8.
      *> Flags of the "set" field of the error detail.
       78 RM-COMBUSTION-DETAIL-EXPECTED        VALUE 1.
       78 RM-COMBUSTION-DETAIL-FOUND           VALUE 2.
       78 RM-COMBUSTION-DETAIL-INDEX           VALUE 4.
       78 RM-COMBUSTION-DETAIL-EXPECTED-VALUE  VALUE 8.
       78 RM-COMBUSTION-DETAIL-FOUND-VALUE     VALUE 16.
