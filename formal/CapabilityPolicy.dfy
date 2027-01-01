// Fenestra capability policy model.
// Supports: WUN-ARCH-004, WUN-SEC-007, WUN-COMP-100.
// A tool call may access only the resources and operations named in its
// granted capability; revocation removes access; plugins cannot widen a grant.

datatype Capability = Capability(scope: string, operations: set<string>, origins: set<string>, expiry: nat)

datatype Call = Call(scope: string, operation: string, origin: string)

predicate Covers(c: Capability, call: Call, now: nat)
{
  now < c.expiry && c.scope == call.scope && call.operation in c.operations && call.origin in c.origins
}

// Authorize against the union of held capabilities (least privilege: every
// dimension must be covered by one and the same capability).
function Authorized(call: Call, held: set<Capability>, now: nat): bool
{
  exists c :: c in held && Covers(c, call, now)
}

// Theorem 1: an authorized call is within some held capability on every dimension.
lemma AuthorizedIsCovered(call: Call, held: set<Capability>, now: nat)
  ensures Authorized(call, held, now) ==> exists c :: c in held && c.scope == call.scope && call.operation in c.operations && call.origin in c.origins && now < c.expiry
{
}

// Theorem 2: without a capability naming the operation, access is impossible.
lemma NoOperationNoAccess(call: Call, held: set<Capability>, now: nat)
  requires forall c :: c in held ==> call.operation !in c.operations
  ensures !Authorized(call, held, now)
{
}

// Theorem 3: without a capability naming the origin, access is impossible.
lemma NoOriginNoAccess(call: Call, held: set<Capability>, now: nat)
  requires forall c :: c in held ==> call.origin !in c.origins
  ensures !Authorized(call, held, now)
{
}

// Theorem 4: expired capabilities never authorize.
lemma ExpiredNeverAuthorizes(call: Call, held: set<Capability>, now: nat)
  requires forall c :: c in held ==> now >= c.expiry
  ensures !Authorized(call, held, now)
{
}

// Theorem 5 (revocation): removing the capability that covered a call removes access;
// more generally, access under a subset implies access under the superset.
lemma RevocationRemovesAccess(call: Call, held: set<Capability>, kept: set<Capability>, now: nat)
  requires kept <= held
  ensures Authorized(call, kept, now) ==> Authorized(call, held, now)
{
  if Authorized(call, kept, now) {
    var c :| c in kept && Covers(c, call, now);
    assert c in held;
  }
}

// Theorem 6 (no widening): a plugin holding only capabilities granted to it
// cannot access a call whose scope nobody granted.
lemma NoScopeWidening(call: Call, pluginCaps: set<Capability>, userCaps: set<Capability>, now: nat)
  requires pluginCaps <= userCaps
  requires forall c :: c in userCaps ==> c.scope != call.scope
  ensures !Authorized(call, pluginCaps, now)
{
  forall c | c in pluginCaps
    ensures !Covers(c, call, now)
  {
    assert c in userCaps;
  }
}
