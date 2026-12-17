# COMBUST-X69-TRANSPORT-PROPERTIES-CHEMICA-GO

Port the public functions that docs/expansion/x69-transport-properties-chemica.md lists as built into go/.
Transport rows are left out (no PLAN row, no oracle). Built kinetics are falloff_rate_lindemann, falloff_rate_troe and falloff_rate_sri.
Go bindings of those three are listed as left out. Follow go/ layout and agree with Rust results. Then run tools/gate.sh.
Next: read src/falloff.rs, go/reaction.go and the falloff tests, then add go/falloff.go and tests.
