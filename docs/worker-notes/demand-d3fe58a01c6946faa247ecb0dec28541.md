I will add the public-function rustdoc section checker and its focused regression coverage.
I will split gate check commands so lint failures stop the gate, and add warning-denying rustdoc.
I will preserve fixture files, dependency rules, and the existing task plan.
I will verify an injected lint fault fails the gate, restore it, and run the complete gate.
Added Rust regression tests first, then implemented recursive public-function section checking and split the lint gate commands; the existing rustdoc step already denies warnings.
