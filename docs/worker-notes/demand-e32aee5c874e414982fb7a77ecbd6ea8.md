Update the eleven specified action pins in ci.yml, npm.yml, and release.yml.
Keep all action inputs and prerequisite test fixtures unchanged.
Run the prerequisite regression tests and the declared project gate.
Check the final diff for the exact pin replacements; this required session note is the only additional file.
Changed exactly eleven pins; all 83 prerequisite tests, action-pin check, and npm workflow check pass. Full gate is running; exact-diff validation confirms only uses lines changed in workflows and no targeted old workflow pins remain.
The launcher snapshot moved HEAD during diff validation, so a HEAD-based change-count assertion saw zero changes; direct pin-count validation passes. Checking against the original base next while the gate continues.
