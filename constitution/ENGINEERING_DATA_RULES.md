# Engineering Data Rules

## Digital weld identity

Every weld has a unique, permanent identifier. A weld record connects project, structure or component, drawing reference, weld number, joint configuration, material identity, applicable WPS, welder, equipment, consumable batch, production events, inspection records, and supporting evidence.

A QR code may be assigned to the weld or work package. Scanning it must open the relevant engineering record.

## Eight engineering data domains

1. **Base material** — grade, thickness, chemistry, carbon equivalent, mechanical properties, delivery condition, traceability, MTR.
2. **Joint configuration** — type, geometry, groove angle, root opening, root face, backing, fit-up, position, restraint.
3. **Welding procedure** — WPS/PQR identity, process, transfer mode, qualified ranges, filler classification, pass sequence, progression, essential variables, code.
4. **Thermal and production conditions** — preheat, interpass, voltage, current, travel speed, heat input, cooling time, thermal history, PWHT.
5. **Consumables** — classification, manufacturer, lot, chemistry, hydrogen designation, storage, exposure, baking, handling.
6. **Production conditions** — welder, equipment, calibration, sequence, environment, interruptions, deviations, timestamps.
7. **Inspection and testing** — VT, MT, PT, UT, RT, hardness, tensile, impact, bend, metallography, reports and images.
8. **Service environment** — operating temperature, loading, vibration, fatigue, corrosion, environment, duration, maintenance.

## Provenance

Every engineering datapoint must retain:

| Field | Purpose |
|---|---|
| Parameter | Engineering parameter |
| Original value | Value as recorded |
| Original unit | Original unit of measurement |
| Normalized value | Converted value, if applicable |
| Normalized unit | Standardized unit |
| Source | Document, instrument, person, or system |
| Source location | Page, section, record, or event |
| Recorded by | User or system |
| Timestamp | Date and time |
| Classification | Specified, measured, calculated, estimated, unknown |
| Verification | Verified, unverified, conflicting |
| Notes | Supporting context |

Never silently replace an original measurement with a converted or corrected value. Preserve the original record and store normalized values separately.

## Specified versus actual

Store separately:

- WPS specified values
- Actual production values
- Calculated values
- Estimated values
- Unknown values

The system identifies and documents discrepancies. It must not conclude that a deviation caused a defect or failure.

## Record identity and integrity

- Globally unique identifiers
- Versioned records
- Explicit verification state
- Immutable original evidence
- Traceable changes
