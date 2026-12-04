I will inspect the existing Perl documentation implementation and the retained gate failure.
I will keep the task scope and existing acceptance tests, correcting the permitted files only.
I will run the focused Perl checks and the declared gate, and record the outcome here.
Focused tests first failed because the shared library was absent. Deferred example/test runtime imports, added a syntax-check regression with the binding blocked, and started the offline C-library build.
The documentation test now passes with the built library. Corrected the runtime-import plan call syntax in the distribution test. The regression rejects the original example; a temporary document mutation fails and names output line 1. Full gate is running.
Focused prove passes all 102 assertions. The separate negative-check harness needs its reconstruction adjusted for perltidy formatting before its result can be recorded; the actual test suite passes.
Negative checks now confirmed: the retained original example fails the dependency-blocking syntax regression; changing the documented output in a temporary copy makes 20-docs.t fail with example output line 1. Perlcritic passes the three changed Perl files.
