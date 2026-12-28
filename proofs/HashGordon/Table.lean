import HashGordon.Model

namespace HashGordon

def origins : List Origin := [.given, .download, .independent]

def standings : List Standing := [.strong, .weak, .differs, .silent, .unavailable, .malicious]

def everySource : List Source :=
  origins.flatMap fun origin =>
    [false, true].flatMap fun signed =>
      standings.map fun standing => Source.mk origin signed standing

def everyList : List (List Source) :=
  [[]] ++ everySource.map (fun a => [a]) ++
    everySource.flatMap (fun a => everySource.map fun b => [a, b])

def everyCase : List Case :=
  everyList.flatMap fun sources =>
    [Signed.nothing, .file, .wrong].flatMap fun signed =>
      [Past.unseen, .same, .different].flatMap fun past =>
        [false, true].map fun accept => Case.mk sources signed past accept

def letter : Verdict -> Char
  | .verified .signedFile => 'V'
  | .verified .signedList => 'L'
  | .corroborated => 'C'
  | .matched .given => 'G'
  | .matched .download => 'D'
  | .matched .independent => 'I'
  | .unverified .firstSeen => 'F'
  | .unverified .unchanged => 'U'
  | .unverified .notListed => 'N'
  | .unverified .changeAccepted => 'A'
  | .unverified .weakOnly => 'W'
  | .failed .mismatch => 'M'
  | .failed .changed => 'H'
  | .failed .badSignature => 'S'

def outcome (c : Case) : Char :=
  if flagged c then (letter (judge c)).toLower else letter (judge c)

def width : Nat := 96

def lines (letters : Array Char) : String :=
  let count := (letters.size + width - 1) / width
  let line := fun i => String.ofList (letters.extract (i * width) ((i + 1) * width)).toList
  String.join ((List.range count).map fun i => line i ++ "\n")

def table : String :=
  lines (everyCase.map outcome).toArray

end HashGordon
