Plan: the x69 doc lists three falloff functions as built (Lindemann, Troe, SRI).
Add them to the Ada port (ada/, new child unit) and the Perl binding (perl/), replay tests/data/falloff.tsv
as tests/falloff.rs does, update the doc, run tools/gate.sh. Packet scope omits ada/ and perl/, but the intent requires them.
- 1: read AGENTS.md and the doc; next: read falloff.rs and the Ada/Perl layouts.
- 2026-12-17T06:00:31Z launcher: no commit for 60 s; 214 s elapsed. Files changed so far: ada/src/ricemath_combustion_falloff.adb, ada/src/ricemath_combustion_falloff.ads, ada/tests/combustion_tests.adb, ada/tests/falloff_tests.adb, ada/tests/falloff_tests.ads, docs/worker-notes/demand-a455123bbabd4d26baff0171028ddd46.md, perl/MANIFEST, perl/lib/Math/RiceMath/Combustion/Falloff.pm, perl/t/04-falloff.t.
