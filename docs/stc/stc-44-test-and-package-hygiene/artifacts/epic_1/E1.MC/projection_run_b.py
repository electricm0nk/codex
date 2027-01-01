"""Run B re-projection at E1.MC. Same card formulas as artifacts/epic_0/E0.4/projection.py (Run B block); inputs
re-measured at E1.MC are marked M-E1.MC, the rest are E0.4's (M) or marked EST. Reads nothing.
Run: python3 artifacts/epic_1/E1.MC/projection_run_b.py"""
H = 3600.0
# M (E0.4): card overheads, verdict unit, wave apply
e01_cargo = 461.7 + 11813.3 + 2.3 + 11191.4 + 430.6 + 3457.9 + 437.0 + 4168.9 + 54.8 + 4514.1
OH_CARGO = (43022.0 - e01_cargo) / H      # E0.1 wall less its timed cargo
OH_NOCARGO = 1031 / H                     # E0.3
VERDICT_PLAN_S = 10 * 35 / 3              # EST x10 over the n=3 sample, kept (E3.1's agent time was not measured)
WAVE_APPLY_S = 146.3
PARALLEL = 6
FRONTEND = 0.25                           # EST
VERIFY_NONCARGO = 0.5                     # EST
# M-E1.MC: one Run B sweep in a NEW lane tree = E1.1's second-tree build with the shared cache (root 185.6 s,
# desktop 436.7 s, E1.1 receipt) + this card's run steps (root 629.9 s, desktop 273.2 s, E1.MC/*-warm.json)
S_B = (185.6 + 629.9 + 436.7 + 273.2) / H
# EST: a sweep that includes the slow tier (E5.1's full verify) is not measured; E1.9's S1 (1.80 h, all 8,890 +
# 1,789 tests at the config profile, before the slow tier existed) is the stand-in
S_FULL = (541.17 + 4164.59 + 728.753 + 1049.765) / H
# M-E1.MC: populations, `python3 scripts/package_name_guard.py --hits <f>` at acb5040bf6
PATH_READ_HITS = 165                       # was 172
STRING_DATA_FILES = 940                    # was 997

b = {}
b["E4.1"] = 2 * OH_NOCARGO
b["E4.2"] = OH_CARGO + S_B + PATH_READ_HITS * VERDICT_PLAN_S / H
b["E4.3"] = OH_CARGO + STRING_DATA_FILES * VERDICT_PLAN_S / H / PARALLEL + 3 * (WAVE_APPLY_S / H + S_B + OH_NOCARGO)
b["E4.4"] = OH_CARGO + 2 * OH_NOCARGO + 1.0
b["E4.5"] = OH_NOCARGO
b["E4.MC"] = OH_CARGO + S_B + FRONTEND
b["E5.1"] = OH_CARGO + S_B + (S_FULL + VERIFY_NONCARGO)
b["E5.2"] = OH_NOCARGO
b["E5.3"] = OH_NOCARGO + 0.5 + 0.75 + 1.0
if __name__ == "__main__":
    print(f"S_B {S_B:.3f} h  S_FULL {S_FULL:.3f} h  OH_CARGO {OH_CARGO:.3f} h")
    for k, v in b.items():
        print(f"{k}\t{v:.2f}")
    t = sum(b.values())
    print(f"Run B\t{t:.2f} h = {t/24:.2f} days (E0.4 / E1.9 re-plan: 39.57 h = 1.65 days)")
