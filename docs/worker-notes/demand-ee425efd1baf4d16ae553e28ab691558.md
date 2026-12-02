Plan: add flame::cj_detonation (one-gamma CJ closed form), spec, generator, test, data.
Form: H=(g^2-1)q_rt/(2g); M=sqrt(1+H)+sqrt(H) (no cancellation); p=(1+gM^2)/(g+1); rho=(g+1)M^2/(1+gM^2); T=p/rho form.
No NoValue variant exists in Error: nonfinite result uses NoSolution.
Wrote test+spec; running gate next.
- 2026-12-02T05:20:13Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-ee425efd1baf4d16ae553e28ab691558.md, spec/cjdetonation.yaml, src/flame.rs, tests/cjdetonation.rs, tests/data/cjdetonation.tsv, tests/data/cjdetonation_f32.tsv, tools/oracle/gen_cjdetonation.py.
Gate green; committing.
