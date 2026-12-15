#!/usr/bin/env bash
# Merge a pull request, then clean up its branch ONLY when GitHub reports it MERGED.
#
#   scripts/merge_pr.sh <PR number>
#
# Earned: a merge chained with cleanup by ';' failed on a conflict, the cleanup still ran, the remote branch was
# deleted and GitHub closed the PR. Here nothing is deleted unless the state read back after the merge is MERGED.
#
# Steps: refuse (exit 1, nothing changed) unless the PR is OPEN, MERGEABLE and every check passed (or skipped);
# merge with `gh pr merge <n> --merge`; read the state again; if MERGED and the head branch is not develop, test,
# main or tranche-*: remove a clean worktree holding the branch (a dirty one is kept), delete the local branch
# (kept if its tip is not the PR's head commit) and the remote branch (already gone is fine).
# Exit 0 = merged and cleaned; 1 = refused or merge failed; 2 = bad argument; 3 = merged, cleanup left something.
set -uo pipefail

n="${1:-}"
[[ "$n" =~ ^[0-9]+$ ]] || { echo "usage: scripts/merge_pr.sh <PR number>" >&2; exit 2; }

view() { gh pr view "$n" --json state,headRefName,mergeable,headRefOid \
           --jq '[.state,.headRefName,.mergeable,.headRefOid]|@tsv'; }

echo "step 1: read PR #$n"
IFS=$'\t' read -r state head mergeable oid < <(view) || { echo "refused: cannot read PR #$n"; exit 1; }
echo "  state=$state head=$head mergeable=$mergeable head_oid=$oid"
[[ "$state" == OPEN ]] || { echo "refused: PR #$n is $state, not OPEN"; exit 1; }
[[ "$mergeable" == MERGEABLE ]] || { echo "refused: PR #$n is $mergeable, not MERGEABLE"; exit 1; }

echo "step 2: read checks"
checks="$(gh pr checks "$n" 2>/dev/null)"  # exit 8 = pending, 1 = failed; the rows decide, not the exit code
total=$(awk -F'\t' 'NF>=2{n++} END{print n+0}' <<<"$checks")
bad=$(awk -F'\t' 'NF>=2 && $2!="pass" && $2!="skipping"{print $1": "$2}' <<<"$checks")
if (( total == 0 )) || [[ -n "$bad" ]]; then
  echo "refused: not every check passed (rows: $total)"; [[ -n "$bad" ]] && sed 's/^/  /' <<<"$bad"
  exit 1
fi
echo "  $total checks, all pass or skipping"

echo "step 3: gh pr merge $n --merge"
gh pr merge "$n" --merge; merge_rc=$?
IFS=$'\t' read -r state _ _ _ < <(view)
echo "step 4: state after merge: ${state:-unknown} (merge exit $merge_rc)"
if [[ "$state" != MERGED ]]; then
  echo "NOT MERGED: no cleanup; nothing deleted"; exit 1
fi
echo "PR #$n MERGED"

if [[ "$head" =~ ^(develop|test|main|tranche-.*)$ ]]; then
  echo "cleanup skipped: $head is a protected branch name"; exit 0
fi

left=0
echo "step 5: worktree holding $head"
wt=$(git worktree list --porcelain | awk -v b="branch refs/heads/$head" '/^worktree /{p=substr($0,10)} $0==b{print p}')
if [[ -z "$wt" ]]; then
  echo "  none"
elif [[ "$wt" == "$(git rev-parse --show-toplevel)" ]]; then
  echo "  kept: $wt is the tree this script runs in; run it from another tree"; left=1
elif [[ -n "$(git -C "$wt" status --porcelain)" ]]; then
  echo "  kept: $wt has uncommitted changes"; left=1
else
  git worktree remove "$wt" && echo "  removed $wt" || { echo "  kept: worktree remove failed"; left=1; }
fi

echo "step 6: local branch $head"
if ! git show-ref --verify --quiet "refs/heads/$head"; then
  echo "  none"
elif (( left )); then
  echo "  kept: its worktree is kept"
elif [[ "$(git rev-parse "refs/heads/$head")" != "$oid" ]]; then
  echo "  kept: local tip is not the PR's head $oid (unpushed work?)"; left=1
else
  git branch -D "$head" && echo "  deleted" || { echo "  kept: branch -D failed"; left=1; }
fi

echo "step 7: remote branch origin/$head"
git ls-remote --exit-code --heads origin "$head" >/dev/null; rc=$?
if (( rc == 0 )); then
  git push origin --delete "$head" && echo "  deleted" || { echo "  kept: push --delete failed"; left=1; }
elif (( rc == 2 )); then
  echo "  already gone"
else
  echo "  unknown: ls-remote exit $rc"; left=1
fi

if (( left )); then echo "PR #$n merged; cleanup left something (see 'kept' above)"; exit 3; fi
echo "PR #$n merged and cleaned up"
