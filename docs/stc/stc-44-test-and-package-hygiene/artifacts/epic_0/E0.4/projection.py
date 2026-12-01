"""Run-plan arithmetic for E0.4. Every input is a measured figure (M, with its source) or a marked estimate (EST).
Run: python3 artifacts/epic_0/E0.4/projection.py   (from the package folder or anywhere; it reads nothing)."""
H = 3600.0

# --- M: E0.1 timing JSONs (artifacts/epic_0/E0.1/*.json; timing-baseline.md table) ---
root_cold_build, root_cold_run = 461.7, 11813.3          # local-root-cold
root_warm_build, root_warm_run = 2.3, 11191.4            # local-root-warm
root_ci_build, root_ci_run = 430.6, 3457.9               # local-root-ci-profile-cold
desk_cold_build, desk_cold_run = 437.0, 4168.9           # local-desktop-cold
desk_warm_build, desk_warm_run = 54.8, 4514.1            # local-desktop-warm
# M: E1.9, profile from .cargo/config.toml, cold, quiet box (artifacts/epic_1/E1.9/root-run4.json, desktop-run2.json).
# Replaces E0.4's EST (desktop scaled by the root ratio: 437.0 + 1,220.3 s) and E0.1's env-var root run in S1.
e19_root_build, e19_root_run = 541.17, 4164.59
desk_ci_build, desk_ci_run = 728.753, 1049.765

S0 = (root_cold_build + root_cold_run + desk_cold_build + desk_cold_run) / H   # one root+desktop sweep today
S1 = (e19_root_build + e19_root_run + desk_ci_build + desk_ci_run) / H        # the same after E1.9 (measured)
D1 = 2 * (desk_warm_build + desk_ci_run) / H                                  # E1.10: desktop before+after, warm

# --- M: card overhead, run 1 (git log --format='%h %ad %s' --date=iso origin/tranche-44) ---
# dispatch = run-handle commit 403819edb4 11:27:07; E0.3 receipt commit c7fbe4c5af 11:44:18 -> 1,031 s (largest no-cargo card)
OH_NOCARGO = 1031 / H
# E0.1: 13:56:13 (after E2.1, softAfter) -> 01:53:15 = 43,022 s; its timed cargo = sum of the 5 local runs
e01_wall = 43022.0
e01_cargo = (root_cold_build + root_cold_run + root_warm_build + root_warm_run + root_ci_build + root_ci_run
             + desk_cold_build + desk_cold_run + desk_warm_build + desk_warm_run)
OH_CARGO = (e01_wall - e01_cargo) / H

# --- M: unit costs measured by E0.4 (receipt "Figures") ---
VERDICT_S = 35 / 3            # 3 verdicts, seed 44, 06:56:55Z -> 06:57:30Z
VERDICT_PLAN_S = 10 * VERDICT_S   # EST: x10 for MERGE partners and SLOW evidence the sample did not chase
WAVE_APPLY_S = 146.3          # scripted rename wave of 309 files, 383 files rewritten (time python3 wave.py)
CENSUS = 1369                 # python3 scripts/test_inventory.py census | awk 'END{print NR}'
SHARD_UNITS = 40              # DEFAULT: units per E3.1 shard (mean 446 lines per unit -> ~17,800 lines per shard)
PARALLEL = 6                  # DEFAULT: read-only shard agents at once
FRONTEND = 0.25               # EST: frontend typecheck + test, not timed by E0.1
VERIFY_NONCARGO = 0.5         # EST: verify.sh non-cargo stages, not timed by E0.1

def shards(n): return -(-n // SHARD_UNITS)
def rounds(n): return -(-shards(n) // PARALLEL)

def plan(S):
    c = {}
    c["E0.4"] = 0.5   # M at the end of this card (receipt)
    # Speed lane, serial: E1.9 -> E1.10 -> E1.1 -> E1.2 -> E1.3 -> E1.4 -> E1.5 -> E1.MC
    c["E1.9"] = OH_CARGO + S1                     # before = E0.1, after = one sweep at the new profile
    c["E1.10"] = OH_CARGO + (D1 if S == S1 else 2 * (desk_warm_build + desk_warm_run) / H)
    c["E1.1"] = OH_CARGO + 2 * S
    c["E1.2"] = OH_CARGO + 2 * S
    c["E1.3"] = OH_CARGO + 2 * (S + VERIFY_NONCARGO)
    c["E1.4"] = OH_CARGO + 2 * S
    c["E1.5"] = OH_CARGO + S
    c["E1.MC"] = OH_CARGO + S + FRONTEND
    # (lane ci, E1.6 - E1.8, runs beside the speed lane and is shorter: not on the critical path)
    del_merge = round(CENSUS / 3)                 # sample: 1 MERGE of 3 verdicts
    challenge = del_merge + round(0.05 * (CENSUS - del_merge))
    c["E3.1"] = rounds(CENSUS) * (OH_NOCARGO + SHARD_UNITS * VERDICT_PLAN_S / H) + OH_NOCARGO
    c["E3.2"] = OH_NOCARGO + challenge * VERDICT_PLAN_S / H / PARALLEL
    c["E3.3"] = OH_CARGO + 2 * S + del_merge * 3 * VERDICT_S / H      # EST: a merge edit = 3 verdicts
    c["E3.4"] = OH_CARGO + S + 4 * (WAVE_APPLY_S / H + S + OH_NOCARGO)  # 1 before-sweep + 4 waves
    c["E3.5"] = OH_CARGO + S
    c["E3.6"] = OH_CARGO + OH_NOCARGO
    c["E3.MC"] = OH_CARGO + S + FRONTEND
    run_a = sum(c.values())
    if S != S1:
        c["E1.9"] = 0.0  # without E1.9 there is no profile card
        run_a = sum(c.values())
    b = {}
    b["E4.1"] = 2 * OH_NOCARGO
    b["E4.2"] = OH_CARGO + S + 172 * VERDICT_PLAN_S / H                         # 172 path-read hits, one writer
    b["E4.3"] = OH_CARGO + 997 * VERDICT_PLAN_S / H / PARALLEL + 3 * (WAVE_APPLY_S / H + S + OH_NOCARGO)
    b["E4.4"] = OH_CARGO + 2 * OH_NOCARGO + 1.0                                  # EST 1.0 h: build the link checker
    b["E4.5"] = OH_NOCARGO
    b["E4.MC"] = OH_CARGO + S + FRONTEND
    b["E5.1"] = OH_CARGO + S + (S + VERIFY_NONCARGO)
    b["E5.2"] = OH_NOCARGO
    b["E5.3"] = OH_NOCARGO + 0.5 + 0.75 + 1.0                                    # EST graphify, PR CI, 3-OS publish
    return c, b, run_a, sum(b.values()), del_merge, challenge

if __name__ == "__main__":
    print(f"S0={S0:.2f} h  S1={S1:.2f} h  D1={D1:.2f} h  desk_ci_run(E1.9)={desk_ci_run:.1f} s")
    print(f"OH_NOCARGO={OH_NOCARGO:.2f} h  OH_CARGO={OH_CARGO:.2f} h  (E0.1 cargo {e01_cargo:.1f} s of {e01_wall:.0f} s)")
    print(f"verdict {VERDICT_S:.1f} s measured, {VERDICT_PLAN_S:.0f} s planned; E3.1 shards {shards(CENSUS)}, rounds {rounds(CENSUS)}")
    for name, S in (("WITH E1.9 (plan)", S1), ("WITHOUT E1.9", S0)):
        c, b, a, rb, dm, ch = plan(S)
        print(f"\n== {name}: sweep = {S:.2f} h; E3.2 population {ch} (DELETE+MERGE {dm})")
        for k, v in list(c.items()) + list(b.items()):
            print(f"  {k:6s} {v:6.2f} h")
        print(f"  Run A {a:.2f} h = {a/24:.2f} days;  Run B {rb:.2f} h = {rb/24:.2f} days")
    warm_base = root_warm_build + root_warm_run + desk_warm_build + desk_warm_run
    print(f"\nwarm baseline root+desktop = {root_warm_build + root_warm_run:.1f} + {desk_warm_build + desk_warm_run:.1f} = {warm_base:.1f} s")
    print(f"root at CI profile (cold) = {root_ci_build + root_ci_run:.1f} s; x1.05 = {(root_ci_build + root_ci_run)*1.05:.1f}")
    print(f"root at the config profile (E1.9, cold) = {e19_root_build + e19_root_run:.1f} s")
    print(f"desktop at CI profile (E1.9, cold) = {desk_ci_build + desk_ci_run:.1f} s; x1.05 = {(desk_ci_build + desk_ci_run)*1.05:.1f}")
    print(f"target 4100 + 1800 = 5900 s = {5900/warm_base*100:.1f} % of the warm baseline")
