Review finding: cobol/shim/rm_cobol_shim.h is outside the packet scope.
Fix: the row does not need a header. Prototypes moved into rm_cobol_shim.c and rm_cobol_note.c; header removed.
Both C files compile with the v1 gcc flags and -fanalyzer with no warning.
Done; the full gate was not run in this session.
