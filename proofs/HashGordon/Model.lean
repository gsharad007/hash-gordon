namespace HashGordon

inductive Origin
  | given
  | download
  | independent
  deriving DecidableEq, Repr

inductive Standing
  | strong
  | weak
  | differs
  | silent
  | unavailable
  | malicious
  deriving DecidableEq, Repr

structure Source where
  origin : Origin
  signed : Bool
  standing : Standing
  deriving DecidableEq, Repr

inductive Signed
  | nothing
  | file
  | wrong
  deriving DecidableEq, Repr

inductive Past
  | unseen
  | same
  | different
  deriving DecidableEq, Repr

structure Case where
  sources : List Source
  signed : Signed
  past : Past
  accept : Bool

inductive Proven
  | signedFile
  | signedList
  deriving DecidableEq, Repr

inductive Why
  | firstSeen
  | unchanged
  | notListed
  | changeAccepted
  | weakOnly
  deriving DecidableEq, Repr

inductive Fault
  | mismatch
  | changed
  | badSignature
  deriving DecidableEq, Repr

inductive Verdict
  | verified (proof : Proven)
  | corroborated
  | matched (origin : Origin)
  | unverified (why : Why)
  | failed (fault : Fault)
  deriving DecidableEq, Repr

def differing (sources : List Source) : Bool :=
  sources.any (fun source => source.standing == .differs)

def fault (c : Case) : Option Fault :=
  if c.signed = .wrong then some .badSignature
  else if differing c.sources then some .mismatch
  else if c.past = .different /\ c.accept = false then some .changed
  else none

def strong (sources : List Source) : List Source :=
  sources.filter (fun source => source.standing == .strong)

def has (origin : Origin) (sources : List Source) : Bool :=
  sources.any (fun source => source.origin == origin)

def agreed (sources : List Source) : Option Verdict :=
  if has .given sources && has .download sources then some .corroborated
  else if has .given sources then some (.matched .given)
  else if has .download sources then some (.matched .download)
  else if has .independent sources then some (.matched .independent)
  else none

def unnamed (sources : List Source) : Bool :=
  sources.any (fun source => source.origin != .independent && source.standing == .silent)

def unpublished : Past -> Why
  | .unseen => .firstSeen
  | .same => .unchanged
  | .different => .changeAccepted

def why (c : Case) : Why :=
  if c.sources.any (fun source => source.standing == .weak) then .weakOnly
  else if unnamed c.sources then .notListed
  else unpublished c.past

def passed (c : Case) : Verdict :=
  if c.signed = .file then .verified .signedFile
  else if (strong c.sources).any (fun source => source.signed) then .verified .signedList
  else (agreed (strong c.sources)).getD (.unverified (why c))

def judge (c : Case) : Verdict :=
  match fault c with
  | some found => .failed found
  | none => passed c

def flagged (c : Case) : Bool :=
  c.sources.any (fun source => source.standing == .malicious)

def code (c : Case) : Nat :=
  if flagged c then 1
  else
    match judge c with
    | .verified _ => 0
    | .failed _ => 1
    | _ => 2

end HashGordon
