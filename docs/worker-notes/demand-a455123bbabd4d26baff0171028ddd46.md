Plan: the x69 doc lists three falloff functions as built (Lindemann, Troe, SRI).
Add them to the Ada port (ada/, new child unit) and the Perl binding (perl/), replay tests/data/falloff.tsv
as tests/falloff.rs does, update the doc, run tools/gate.sh. Packet scope omits ada/ and perl/, but the intent requires them.
- 1: read AGENTS.md and the doc; next: read falloff.rs and the Ada/Perl layouts.
