// Fenestra memory lifecycle model.
// Supports: WUN-SEC-009, WUN-STOR-004, WUN-STOR-013, WUN-COMP-099.
// Memory is scoped, retained for a bounded period, editable, exportable and
// deletable; credential-like content is never stored; retrieval never crosses
// scopes; deletion removes the entry and nothing reintroduces it.

datatype Kind = Fact | SessionSummary | Suggestion

datatype Entry = Entry(id: nat, scope: string, kind: Kind, text: string, created: nat, retentionDays: nat)

predicate Expired(e: Entry, now: nat)
{
  e.retentionDays > 0 && now >= e.created + e.retentionDays * 86400
}

// Abstract predicate standing in for the credential detector
// (fcl_ai::looks_sensitive). Model boundary: its completeness is an assumption.
predicate LooksSensitive(text: string)

datatype Store = Store(entries: set<Entry>, nextId: nat)

// Invariant maintained by every operation: no stored entry looks sensitive.
predicate NoSecrets(s: Store)
{
  forall e :: e in s.entries ==> !LooksSensitive(e.text)
}

function Initial(): Store
  ensures NoSecrets(Initial())
{
  Store({}, 0)
}

// Storing requires non-sensitive text (enforced by the implementation).
function Remember(s: Store, scope: string, k: Kind, text: string, now: nat, retention: nat): (r: Store)
  requires !LooksSensitive(text) && NoSecrets(s)
  requires forall e :: e in s.entries ==> e.id != s.nextId
  ensures NoSecrets(r)
  ensures r.entries == s.entries + {Entry(s.nextId, scope, k, text, now, retention)}
  ensures |r.entries| == |s.entries| + 1
{
  Store(s.entries + {Entry(s.nextId, scope, k, text, now, retention)}, s.nextId + 1)
}

// Sensitive text cannot be stored: the precondition is the contract the
// implementation enforces before calling the store.
lemma SensitiveNeverStored(s: Store, scope: string, k: Kind, text: string, now: nat, retention: nat)
  requires NoSecrets(s) && LooksSensitive(text)
  ensures !NoSecrets(Store(s.entries + {Entry(999, scope, k, text, now, retention)}, s.nextId))
{
  assert Entry(999, scope, k, text, now, retention) in Store(s.entries + {Entry(999, scope, k, text, now, retention)}, s.nextId).entries;
  assert LooksSensitive(Entry(999, scope, k, text, now, retention).text);
}

// Retrieval is confined to one scope: results never include another scope.
function Lookup(s: Store, scope: string): set<Entry>
{
  set e | e in s.entries && e.scope == scope
}

lemma LookupStaysInScope(s: Store, scope: string)
  ensures forall e :: e in Lookup(s, scope) ==> e.scope == scope
{
}

lemma LookupFindsScopedEntries(s: Store, scope: string, e: Entry)
  requires e in s.entries && e.scope == scope
  ensures e in Lookup(s, scope)
{
}

// Editing never changes scope or identity; the edited text is still checked.
function Edit(s: Store, id: nat, text: string): (r: Store)
  requires !LooksSensitive(text)
  requires NoSecrets(s)
  ensures NoSecrets(r)
  ensures forall e :: e in r.entries ==> e.id == id || e in s.entries
{
  Store(set e | e in s.entries :: if e.id == id then Entry(e.id, e.scope, e.kind, text, e.created, e.retentionDays) else e, s.nextId)
}

lemma EditPreservesScope(s: Store, id: nat, text: string)
  requires !LooksSensitive(text) && NoSecrets(s)
  ensures forall e :: e in Edit(s, id, text).entries ==> exists o :: o in s.entries && o.id == e.id && o.scope == e.scope && o.kind == e.kind
{
}

// Deletion removes exactly the named entry.
function Forget(s: Store, id: nat): (r: Store)
  requires NoSecrets(s)
  ensures NoSecrets(r)
  ensures forall e :: e in s.entries && e.id != id <==> e in r.entries
  ensures forall e :: e in r.entries ==> e.id != id
{
  Store(set e | e in s.entries && e.id != id :: e, s.nextId)
}

// Purging removes every expired entry and keeps every unexpired one.
function Purge(s: Store, now: nat): (r: Store)
  requires NoSecrets(s)
  ensures NoSecrets(r)
  ensures forall e :: e in s.entries && !Expired(e, now) <==> e in r.entries
  ensures forall e :: e in r.entries ==> !Expired(e, now)
{
  Store(set e | e in s.entries && !Expired(e, now) :: e, s.nextId)
}

// Export is a faithful copy: exactly the stored entries leave the store.
function Export(s: Store): set<Entry>
  ensures Export(s) == s.entries
{
  s.entries
}

// Deletion of a whole scope leaves no entry of that scope and keeps others.
function ForgetScope(s: Store, scope: string): (r: Store)
  requires NoSecrets(s)
  ensures forall e :: e in r.entries ==> e.scope != scope
  ensures forall e :: e in s.entries && e.scope != scope <==> e in r.entries
{
  Store(set e | e in s.entries && e.scope != scope :: e, s.nextId)
}

// Composing purge then forget-scope never reintroduces an entry.
lemma DeletionIsStable(s: Store, scope: string, now: nat)
  requires NoSecrets(s)
  ensures forall e :: e in ForgetScope(Purge(s, now), scope).entries ==> e in s.entries && e.scope != scope && !Expired(e, now)
{
  var p := Purge(s, now);
  var r := ForgetScope(p, scope);
  forall e | e in r.entries
    ensures e in s.entries && e.scope != scope && !Expired(e, now)
  {
    assert e in p.entries;
  }
}
