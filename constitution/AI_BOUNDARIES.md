# AI Boundaries

The AI system is developed in stages. Only Stage 1 is in the initial build.

| Stage | Responsibility | Initial build |
|---|---|---|
| 1. Procedure analysis | Collect and validate engineering data | Yes |
| 2. Defect analysis | Classify physical observations | No |
| 3. Metallurgical analysis | Interpret microstructure and test results | No |
| 4. Failure analysis | Evaluate competing failure hypotheses | No |
| 5. Engineering review | Review and approve conclusions | Later |

## Initial agent responsibilities

1. Read supplied WPS and PQR documents.
2. Identify material specifications.
3. Extract welding procedure variables.
4. Identify qualified ranges.
5. Extract production records.
6. Identify consumable information.
7. Extract inspection and testing records.
8. Organize engineering datapoints.
9. Compare specified and actual values.
10. Identify missing information.
11. Identify inconsistent records.
12. Identify values outside documented procedure limits.
13. Produce a traceable engineering evidence package.

## Prohibited

The initial agent must not:

- Diagnose failure mechanisms
- Assign root causes
- Rank possible causes
- Invent missing production values
- Treat estimates as measured values
- Silently alter original documentation
- Accept its own extracted data as verified
- Recommend corrective actions based on an assumed failure mechanism
- Present an unsupported engineering conclusion as fact

## Output requirements

Each extracted finding must contain:

- Extracted parameter
- Value
- Unit
- Source document
- Source page or section
- Extraction confidence, where available
- Data classification
- Verification status
- Associated weld or component
- Human review status

A human engineer must be able to inspect the original evidence and approve or reject proposed values.

AI-generated results enter the system as proposed information, not accepted engineering facts.

Python may perform OCR, document extraction, image processing, and model integration. Rust remains the authoritative system for engineering records, validation, workflow, and API contracts.
