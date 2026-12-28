import HashGordon.Model

namespace HashGordon

theorem judge_failed_iff (c : Case) : (exists f, judge c = .failed f) <-> Not (fault c = none) := by
  unfold judge
  cases h : fault c with
  | some f => simp
  | none =>
    simp only [not_true, iff_false, not_exists]
    intro f
    unfold passed agreed
    repeat' split
    all_goals simp [Option.getD]

theorem passed_of_not_failed (c : Case) (h : forall f, Not (judge c = .failed f)) :
    fault c = none /\ judge c = passed c := by
  unfold judge at *
  cases hf : fault c with
  | some f => simp [hf] at h
  | none => simp

theorem differing_source_fails (c : Case) (s : Source) (member : List.Mem s c.sources)
    (differs : s.standing = .differs) : exists f, judge c = .failed f := by
  rw [judge_failed_iff]
  have : differing c.sources = true := by
    unfold differing
    rw [List.any_eq_true]
    exact Exists.intro s (And.intro member (by simp [differs]))
  unfold fault
  split
  . simp
  . simp

theorem wrong_signature_fails (c : Case) (wrong : c.signed = .wrong) :
    judge c = .failed .badSignature := by
  simp [judge, fault, wrong]

theorem unaccepted_change_fails (c : Case) (changed : c.past = .different)
    (refused : c.accept = false) : exists f, judge c = .failed f := by
  rw [judge_failed_iff]
  unfold fault
  repeat' split
  all_goals simp_all

theorem agreed_is_never_verified (l : List Source) (p : Proven) :
    Not (agreed l = some (.verified p)) := by
  unfold agreed
  repeat' split
  all_goals simp

theorem verified_needs_a_signature (c : Case) (p : Proven) (h : judge c = .verified p) :
    c.signed = .file \/
      exists s, List.Mem s c.sources /\ s.signed = true /\ s.standing = .strong := by
  have np : forall f, Not (judge c = .failed f) := by intro f; rw [h]; simp
  rw [(passed_of_not_failed c np).2] at h
  unfold passed at h
  split at h
  . exact Or.inl (by assumption)
  . split at h
    . rename_i signed
      unfold strong at signed
      rw [List.any_eq_true] at signed
      cases signed with
      | intro s found =>
        have filtered := List.mem_filter.mp found.1
        have strongly : s.standing = .strong := by simpa using filtered.2
        exact Or.inr (Exists.intro s (And.intro filtered.1 (And.intro found.2 strongly)))
    . cases ha : agreed (strong c.sources) with
      | none => simp [ha] at h
      | some v =>
        simp [ha] at h
        rw [h] at ha
        exact absurd ha (agreed_is_never_verified _ p)

theorem weak_hashes_never_confirm (c : Case)
    (none_strong : forall s, List.Mem s c.sources -> Not (s.standing = .strong))
    (unsigned : Not (c.signed = .file)) :
    (exists w, judge c = .unverified w) \/ (exists f, judge c = .failed f) := by
  have empty : strong c.sources = [] := by
    unfold strong
    rw [List.filter_eq_nil_iff]
    intro s member
    simpa using none_strong s member
  unfold judge
  cases fault c with
  | some f => exact Or.inr (Exists.intro f rfl)
  | none =>
    refine Or.inl (Exists.intro (why c) ?_)
    simp [passed, unsigned, empty, agreed, has]

theorem strong_from (origin : Origin) (sources : List Source)
    (found : has origin (strong sources) = true) :
    exists s, List.Mem s sources /\ s.origin = origin /\ s.standing = .strong := by
  unfold has at found
  rw [List.any_eq_true] at found
  cases found with
  | intro s held =>
    unfold strong at held
    have filtered := List.mem_filter.mp held.1
    have from_there : s.origin = origin := by simpa using held.2
    have strongly : s.standing = .strong := by simpa using filtered.2
    exact Exists.intro s (And.intro filtered.1 (And.intro from_there strongly))

theorem corroborated_needs_two_who_vouch (c : Case) (h : judge c = .corroborated) :
    (exists s, List.Mem s c.sources /\ s.origin = .given /\ s.standing = .strong) /\
    (exists s, List.Mem s c.sources /\ s.origin = .download /\ s.standing = .strong) := by
  have np : forall f, Not (judge c = .failed f) := by intro f; rw [h]; simp
  rw [(passed_of_not_failed c np).2] at h
  unfold passed at h
  split at h
  . simp at h
  . split at h
    . simp at h
    . unfold agreed at h
      split at h
      . rename_i both
        rw [Bool.and_eq_true] at both
        exact And.intro (strong_from _ _ both.1) (strong_from _ _ both.2)
      . repeat' split at h
        all_goals simp at h

theorem databases_alone_never_corroborate (c : Case)
    (independent : forall s, List.Mem s c.sources -> s.origin = .independent) :
    Not (judge c = .corroborated) := by
  intro h
  cases (corroborated_needs_two_who_vouch c h).1 with
  | intro s held =>
    have both := (independent s held.1).symm.trans held.2.1
    exact Origin.noConfusion both

theorem nothing_to_compare_is_never_trusted (c : Case) (empty : c.sources = [])
    (unsigned : Not (c.signed = .file)) :
    (exists w, judge c = .unverified w) \/ (exists f, judge c = .failed f) := by
  apply weak_hashes_never_confirm c _ unsigned
  intro s member
  rw [empty] at member
  cases member

theorem exit_zero_means_verified_and_not_flagged (c : Case) (h : code c = 0) :
    flagged c = false /\ exists p, judge c = .verified p := by
  unfold code at h
  split at h
  . simp at h
  . rename_i clean
    refine And.intro (by simpa using clean) ?_
    split at h
    . exact Exists.intro _ (by assumption)
    . simp at h
    . simp at h

theorem flagged_never_exits_zero (c : Case) (s : Source) (member : List.Mem s c.sources)
    (harmful : s.standing = .malicious) : code c = 1 := by
  have : flagged c = true := by
    unfold flagged
    rw [List.any_eq_true]
    exact Exists.intro s (And.intro member (by simp [harmful]))
  simp [code, this]

theorem order_of_sources_does_not_matter (c : Case) (other : List Source)
    (same : c.sources.Perm other) : judge { c with sources := other } = judge c := by
  have any : forall p : Source -> Bool, other.any p = c.sources.any p :=
    fun p => (same.symm.any_eq (f := p))
  have filtered : (strong other).Perm (strong c.sources) := same.symm.filter _
  have anyStrong : forall p : Source -> Bool, (strong other).any p = (strong c.sources).any p :=
    fun p => filtered.any_eq
  simp [judge, fault, passed, why, differing, unnamed, agreed, has, any, anyStrong]

end HashGordon
