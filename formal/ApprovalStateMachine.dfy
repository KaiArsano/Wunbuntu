// Fenestra approval state machine and exact-action approval binding.
// Supports: WUN-ARCH-003, WUN-SEC-005, WUN-AI-014, WUN-AI-015, WUN-AI-021, WUN-COMP-098.
// Model boundary: this is the abstract policy model of crates/fcl-broker
// (Approvals::consume, Broker::decide, State). It does not model Polkit, the
// kernel, the UI, or the C helper; see formal/README.md for the mapping.

datatype Risk = R0 | R1 | R2 | R3

datatype State =
  | Proposed
  | AwaitingApproval
  | Running
  | Completed
  | Denied
  | Cancelled
  | Failed

predicate Terminal(s: State)
{
  s in {Completed, Denied, Cancelled, Failed}
}

// ---------------------------------------------------------------------------
// Exact-action approval: bound to user, command digest, scope, expiry, single use.
// ---------------------------------------------------------------------------

datatype Rejection = UnknownApproval | ApprovalExpired | ApprovalReplayed | ApprovalMismatch | ApprovalWrongUser | ApprovalRevoked

datatype Approval =
  Approval(user: string, digest: string, scope: string, expiry: nat, used: bool, revoked: bool)

ghost predicate ValidFor(a: Approval, user: string, digest: string, now: nat)
{
  !a.used && !a.revoked && now < a.expiry && a.user == user && a.digest == digest
}

datatype ConsumeResult = Consumed(next: Approval) | Rejected(reason: Rejection)

function Consume(a: Approval, user: string, digest: string, now: nat): ConsumeResult
{
  if a.revoked then Rejected(ApprovalRevoked)
  else if a.user != user then Rejected(ApprovalWrongUser)
  else if a.digest != digest then Rejected(ApprovalMismatch)
  else if now >= a.expiry then Rejected(ApprovalExpired)
  else if a.used then Rejected(ApprovalReplayed)
  else Consumed(Approval(a.user, a.digest, a.scope, a.expiry, true, false))
}

// A consumed approval can never be consumed again, at any later time (replay resistance).
lemma ConsumeIsSingleUse(a: Approval, user: string, digest: string, now: nat)
  ensures Consume(a, user, digest, now).Consumed? ==>
          forall t: nat :: t >= now ==> !Consume(Consume(a, user, digest, now).next, user, digest, t).Consumed?
{
  if Consume(a, user, digest, now).Consumed? {
    var next := Consume(a, user, digest, now).next;
    assert next.used;
    forall t: nat | t >= now
      ensures !Consume(next, user, digest, t).Consumed?
    {
      assert Consume(next, user, digest, t) == Rejected(ApprovalExpired) || Consume(next, user, digest, t) == Rejected(ApprovalReplayed);
    }
  }
}

// Any material change to the bound action invalidates the approval.
lemma MismatchIsRejected(a: Approval, user: string, digest: string, now: nat)
  requires digest != a.digest || user != a.user
  ensures Consume(a, user, digest, now).Rejected?
{
}

lemma ExpiredIsRejected(a: Approval, user: string, digest: string, now: nat)
  requires now >= a.expiry && !a.revoked && a.user == user && a.digest == digest
  ensures Consume(a, user, digest, now).Rejected? && Consume(a, user, digest, now).reason == ApprovalExpired
{
}

lemma RevokedIsRejected(a: Approval, user: string, digest: string, now: nat)
  requires a.revoked
  ensures Consume(a, user, digest, now).Rejected? && Consume(a, user, digest, now).reason == ApprovalRevoked
{
}

// ---------------------------------------------------------------------------
// Policy decision: grants decide, never the model.
// ---------------------------------------------------------------------------

datatype Grant = Grant(scope: string, expiry: nat, autoApproveR2: bool)

predicate Active(g: Grant, now: nat)
{
  now < g.expiry
}

datatype Decision = Allowed | NeedsApproval(osAuthorization: bool) | Deny(missing: string)

ghost function Decide(risk: Risk, requiredScopes: set<string>, grants: set<Grant>, now: nat): Decision
{
  if exists s :: s in requiredScopes && !(exists g :: g in grants && g.scope == s && Active(g, now)) then
    var s :| s in requiredScopes && !(exists g :: g in grants && g.scope == s && Active(g, now));
    Deny(s)
  else if risk == R0 || risk == R1 then Allowed
  else if risk == R2 && (forall s :: s in requiredScopes ==> exists g :: g in grants && g.scope == s && Active(g, now) && g.autoApproveR2) then Allowed
  else if risk == R2 then NeedsApproval(false)
  else NeedsApproval(true)
}

// R3 always requires approval plus OS authorization, whatever the grants say.
lemma PrivilegedAlwaysNeedsApproval(requiredScopes: set<string>, grants: set<Grant>, now: nat)
  requires forall s :: s in requiredScopes ==> exists g :: g in grants && g.scope == s && Active(g, now)
  ensures Decide(R3, requiredScopes, grants, now).NeedsApproval? && Decide(R3, requiredScopes, grants, now).osAuthorization
{
}

// Without a grant for every required scope, nothing is allowed.
lemma MissingScopeNeverAllowed(risk: Risk, requiredScopes: set<string>, grants: set<Grant>, now: nat, s: string)
  requires s in requiredScopes && !(exists g :: g in grants && g.scope == s && Active(g, now))
  ensures Decide(risk, requiredScopes, grants, now).Deny?
{
}

// Revoking grants can only remove authority: an allowed decision under fewer
// grants was also allowed under the larger set (monotonicity).
lemma GrantsMonotone(risk: Risk, requiredScopes: set<string>, small: set<Grant>, big: set<Grant>, now: nat)
  requires small <= big
  ensures Decide(risk, requiredScopes, small, now).Allowed? ==> Decide(risk, requiredScopes, big, now).Allowed?
{
  if Decide(risk, requiredScopes, small, now).Allowed? {
    forall s | s in requiredScopes
      ensures exists g :: g in big && g.scope == s && Active(g, now)
    {
      var g :| g in small && g.scope == s && Active(g, now);
      assert g in big;
    }
    if risk == R2 {
      forall s | s in requiredScopes
        ensures exists g :: g in big && g.scope == s && Active(g, now) && g.autoApproveR2
      {
        var g :| g in small && g.scope == s && Active(g, now) && g.autoApproveR2;
        assert g in big;
      }
    }
  }
}

// ---------------------------------------------------------------------------
// Command lifecycle state machine (WUN-AI-021).
// ---------------------------------------------------------------------------

datatype Event =
  | Submit            // planner proposes a command
  | PolicyAllow       // broker decision Allowed
  | PolicyNeedsApproval
  | Approve           // user approved the exact action
  | DenyEvent         // policy denied (no grant / stopped)
  | ExecuteOk
  | ExecuteFail
  | UserCancel        // stop control / cancellation
  | Timeout

function Next(s: State, e: Event): State
{
  match s {
    case Proposed => match e {
      case PolicyAllow => Running
      case PolicyNeedsApproval => AwaitingApproval
      case DenyEvent => Denied
      case UserCancel => Cancelled
      case Timeout => Failed
      case Submit => Proposed
      case Approve => Denied      // approval without a pending request is not authority
      case ExecuteOk => Proposed
      case ExecuteFail => Proposed
    }
    case AwaitingApproval => match e {
      case Approve => Running
      case DenyEvent => Denied
      case UserCancel => Cancelled
      case Timeout => Failed
      case Submit => AwaitingApproval
      case PolicyAllow => Running
      case PolicyNeedsApproval => AwaitingApproval
      case ExecuteOk => AwaitingApproval
      case ExecuteFail => AwaitingApproval
    }
    case Running => match e {
      case ExecuteOk => Completed
      case ExecuteFail => Failed
      case UserCancel => Cancelled
      case Timeout => Failed
      case Submit => Running
      case PolicyAllow => Running
      case PolicyNeedsApproval => Running
      case Approve => Running
      case DenyEvent => Running
    }
    // Terminal states never change.
    case Completed => Completed
    case Denied => Denied
    case Cancelled => Cancelled
    case Failed => Failed
  }
}

lemma TerminalIsAbsorbing(s: State, e: Event)
  requires Terminal(s)
  ensures Terminal(Next(s, e)) && Next(s, e) == s
{
}

// Execution (Running) is only ever reached through a policy allowance or an
// explicit approval; never directly from a proposal by any other event.
lemma RunningNeedsAuthority(s: State, e: Event)
  ensures Next(s, e) == Running ==> (s == Proposed && e == PolicyAllow) || (s == AwaitingApproval && (e == Approve || e == PolicyAllow)) || s == Running
{
}

function RunOfStates(events: seq<Event>, s0: State): State
  decreases events
{
  if |events| == 0 then s0 else RunOfStates(events[1..], Next(s0, events[0]))
}

// Once terminal, a run of events stays in the same terminal state.
lemma TerminalRunIsStuck(events: seq<Event>, s: State)
  requires Terminal(s)
  ensures RunOfStates(events, s) == s
{
  if |events| != 0 {
    TerminalIsAbsorbing(s, events[0]);
    TerminalRunIsStuck(events[1..], Next(s, events[0]));
  }
}
