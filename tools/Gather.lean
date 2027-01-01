import Lean
open Lean Meta

/-- Did the author write this declaration (rather than Lean generating it)? -/
def written (n : Name) : CoreM Bool := do
  let env ← getEnv
  let shown := privateToUserName n
  if shown.isInternalDetail || isAuxRecursor env n || isNoConfusion env n || env.isProjectionFn n then
    return false
  if (← findDeclarationRanges? n).isNone then return false
  match env.find? n with
  | some (.thmInfo _) => return true
  | some (.axiomInfo i) => return !i.isUnsafe
  | some (.inductInfo i) => return !i.isUnsafe
  | some (.opaqueInfo i) => return !i.isUnsafe
  -- unsafe definitions are outside the logic
  | some (.defnInfo d) => return d.safety != .unsafe && !(← Meta.MetaM.run' (Meta.isMatcher n))
  | _ => return false

def spell (n : Name) : Option String :=
  let plain := n.toString (escape := false)
  let shown := if plain.toName == n then plain else n.toString
  if isPrivateName n || shown.toName == n then some shown else none

/-- Restate Lean's own defining equations of `n` so that they are stored in our module. -/
def equations (n : Name) : MetaM (Array Name) := do
  let some (.defnInfo d) := (← getEnv).find? n | return #[]
  if (← Meta.isProp d.type) then return #[]
  let some eqs ← getEqnsFor? n | return #[]
  let mut out := #[]
  for h : i in [0:eqs.size] do
    let e := eqs[i]
    let info ← getConstInfo e
    let name := Name.str (`_heddle_eq ++ privateToUserName n) s!"e{i}"
    addDecl <| .thmDecl {
      name, levelParams := info.levelParams, type := info.type
      value := mkConst e (info.levelParams.map mkLevelParam) }
    out := out.push name
  return out

unsafe def main (args : List String) : IO Unit := do
  enableInitializersExecution
  let (out, mods) := match args with
    | out :: mods => (out, mods.toArray.map String.toName)
    | _ => ("", #[])
  initSearchPath (← findSysroot)
  let env ← importModules (mods.map fun m => { module := m }) {} (loadExts := true)
  let env := env.setMainModule `HeddleEquations
  let ctx : Core.Context := { fileName := "<heddle>", fileMap := default, maxHeartbeats := 0 }
  let act : CoreM Unit := do
    for m in mods do
      let some idx := (← getEnv).getModuleIdx? m | continue
      for n in (← getEnv).header.moduleData[idx.toNat]!.constNames do
        unless ← written n do continue
        let some shown := spell n | IO.eprintln s!"skipped (unexportable name): {n}"; continue
        IO.println s!"decl\t{m.toString (escape := false)}\t{shown}"
        try
          for e in ← (equations n).run' do
            IO.println s!"eqn\t{shown}\t{e.toString}"
        catch ex => IO.eprintln s!"no equations for {n}: {← ex.toMessageData.toString}"
  let (_, s) ← act.toIO ctx { env }
  writeModule s.env out
