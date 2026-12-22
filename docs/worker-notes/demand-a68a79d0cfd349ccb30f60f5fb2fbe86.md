Repair the reported pyright errors in the reflected-shock oracle generator.
Read the project plan and provenance rules before changing code.
Keep the generator mathematics and generated reference values unchanged.
Run focused reflected-shock checks and the declared project gate.
Reproduced all ten pyright errors; replaced the dynamic mpmath import with a direct import so mp.mpf is a valid type annotation. No mathematics or fixtures changed. Focused checks and the project gate are running.
