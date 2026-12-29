I will read the repository instructions and plan, then inspect the pinned-base workflow files.
I will replace the requested image digest in the two allowed workflow files and add one changelog line.
I will keep the release workflow and all workflow logic unchanged.
I will run focused checks for the digest and changelog because the full gate exceeds the session budget.
The initial prerequisite test run found one stale regex assertion after the digest replacement; I updated it.
The focused Node suite now passes all 91 tests, and a repository search finds no old digest.
Next I am verifying the final staged-on-disk diff and unchanged release workflow, then I will finish.
