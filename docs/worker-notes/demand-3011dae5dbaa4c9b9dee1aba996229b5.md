I will inspect the gate and its called scripts for missing-tool skips.
I will make the preflight report all missing requirements and fail before checks start.
I will add focused regression coverage and run relevant checks without the full gate.
Inspection found partial prerequisite checks, Ada and ARM skips, and optional language-runtime skips; next I will extend the existing Node regression suite before changing behavior.
