// Broker-backed applications for the Fenestra web desktop.
// Every fact shown here is read from the running system through FCL and every
// action goes through the policy broker, so the desktop cannot display
// invented state or do anything the command catalogue does not permit.
import {useEffect,useRef,useState} from 'react'
import {Terminal as XTerm} from 'xterm'
import {FitAddon} from 'xterm-addon-fit'
import 'xterm/css/xterm.css'
import {RefreshCw} from 'lucide-react'
import {api,query,BrokerUnavailable,decisionLabel,fmtBytes,type Preview,type ExecResult} from './fenestra'

export const Row=({title,desc,right,onClick,icon}:any)=>{const I=icon;return <div onClick={onClick} className={`card flex items-center gap-3 px-4 py-3 ${onClick?'cursor-pointer hoverable':''}`}>{I&&<I size={20} className="shrink-0" style={{color:'var(--accent)'}}/>}<div className="flex-1 min-w-0"><div className="font-medium text-sm [overflow-wrap:anywhere]">{title}</div>{desc&&<div className="text-xs [overflow-wrap:anywhere]" style={{color:'var(--muted)'}}>{desc}</div>}</div>{right}</div>}
export const Tgl=({on,onClick,label,disabled}:any)=><button aria-label={label||'Toggle'} aria-pressed={!!on} disabled={!!disabled} onClick={onClick} className="shrink-0 rounded-full transition-colors disabled:opacity-40" style={{width:44,height:24,background:on?'var(--accent)':'rgba(130,145,160,.45)',position:'relative'}}><span className="absolute rounded-full bg-white shadow transition-all" style={{width:18,height:18,top:3,left:on?23:3}}/></button>
export const Seg=({opts,val,set}:any)=><div className="flex flex-wrap gap-1 p-1 rounded-lg" style={{background:'var(--hover)'}}>{opts.map((o:string)=><button key={o} onClick={()=>set(o)} className="px-3 py-1.5 rounded-md text-sm font-medium" style={val===o?{background:'var(--surface)',boxShadow:'0 1px 4px rgba(0,0,0,.2)'}:{color:'var(--muted)'}}>{o}</button>)}</div>
export const ErrBox=({msg,retry}:any)=><div className="card p-3 text-sm" role="alert" style={{borderColor:'#e05252'}}><div>{msg}</div>{retry&&<button className="btn2 text-xs mt-2" onClick={retry}>Retry</button>}</div>
export const Loading=({what='Loading'}:any)=><div className="card p-3 text-sm" style={{color:'var(--muted)'}}>{what}…</div>

const TIER_COLOR:any={R0:'#0e9f6e',R1:'#0f7bd7',R2:'#e88a1d',R3:'#e05252'}
export function Tier({r}:{r:string|undefined}){return <span className="text-[11px] font-bold px-2 py-0.5 rounded-full shrink-0" style={{background:(TIER_COLOR[r||'R0']||'#546e7a')+'22',color:TIER_COLOR[r||'R0']}}>{r||'?'}</span>}

/** Run one FCL line with approval and surface the broker's own words. */
export async function act(fcl:string,approve=true):Promise<{ok:boolean;summary:string;data?:any}>{
 try{const r=await api.execute(fcl,approve,false);const res=r.execution?.results?.[0]
  if(res?.state==='completed')return{ok:true,summary:res.summary||'Done',data:res.data}
  return{ok:false,summary:res?.error||r.errors||(r.needs_approval?'Approval required':'The command did not run'),data:res?.data}}
 catch(e:any){return{ok:false,summary:e.message}}}
const friendly=(e:any)=>e instanceof BrokerUnavailable?e.message:(e?.message||String(e))

/* ---------- Fenestra AI ---------- */
export function AIComp({ctx,initialTab}:any){
 const[tab,setTab]=useState(initialTab||'Goal');const[goal,setGoal]=useState('');const[busy,setBusy]=useState(false)
 const[plan,setPlan]=useState<any>(null);const[preview,setPreview]=useState<Preview|null>(null);const[fcl,setFcl]=useState('')
 const[results,setResults]=useState<ExecResult[]>([]);const[grants,setGrants]=useState<any[]>([]);const[stopped,setStopped]=useState(false)
 const[memory,setMemory]=useState<any[]>([]);const[newMem,setNewMem]=useState('');const[err,setErr]=useState('')
 const log=(what:string,outcome:string)=>ctx.log(what,outcome)
 const refreshPerms=async()=>{try{const g=await api.proxy('grants');setGrants(g.grants||[]);setStopped(!!g.stopped)}catch{}}
 const refreshMem=async()=>{try{const m=await api.proxy('memory',{op:'list'});setMemory(m.entries||[])}catch{}}
 useEffect(()=>{refreshPerms();refreshMem()},[])
 useEffect(()=>{if(initialTab)setTab(initialTab)},[initialTab])
 useEffect(()=>{if(tab==='Permissions')refreshPerms();if(tab==='Memory')refreshMem()},[tab])
 const doPlan=async(g:string)=>{const t=g.trim();if(!t)return;setGoal(t);setBusy(true);setErr('');setResults([])
  try{const r=await api.plan(t);log('Plan requested: '+t,r.plan?'Drafted':'Needs input')
   if(r.plan){setFcl(r.fcl);setPlan(r.plan);setPreview(r.preview||null);setTab('Plan')}
   else{setPlan(null);setPreview(null);setErr(r.needs_input||r.refused||'No plan');setTab('Plan')}
  }catch(e:any){setErr(friendly(e));log('Plan failed',e.message)}finally{setBusy(false)}}
 const run=async(approve:boolean)=>{if(!fcl)return;setBusy(true)
  try{const r=await api.execute(fcl,approve,false);log((approve?'Approved & ran: ':'Ran: ')+fcl,r.ok?'Completed':'Stopped')
   if(r.execution)setResults(r.execution.results||[])
   if(!r.ok&&r.needs_approval){ctx.toast('Fenestra AI',r.needs_approval+' command(s) need your approval before they run.');return}
   if(!r.ok&&r.errors)setErr(r.errors)
  }catch(e:any){setErr(friendly(e));log('Execution failed',e.message)}finally{setBusy(false)}}
 const revoke=async(scope:string)=>{await api.proxy('revoke',{scope});log('Revoked grant '+scope,'Done');refreshPerms()}
 const toggleStop=async()=>{await api.proxy(stopped?'resume':'stop');log(stopped?'AI control resumed':'AI control stopped','Done');refreshPerms()}
 const forget=async(id:string)=>{await api.proxy('memory',{op:'forget',id});log('Memory entry deleted','Done');refreshMem()}
 const remember=async()=>{if(!newMem.trim())return;const r=await api.proxy('memory',{op:'remember',scope:'preferences',kind:'fact',text:newMem.trim()}).catch((e:any)=>({ok:false,errors:e.message}))
  log('Remember: '+newMem,r.ok?'Stored':(r.errors||'Refused'));if(!r.ok)ctx.toast('Memory',r.errors);setNewMem('');refreshMem()}
 return <div className="flex flex-col h-full min-h-0">
  <div className="flex gap-1 px-3 pt-3 flex-wrap"><Seg opts={['Goal','Plan','Permissions','Memory','Audit']} val={tab} set={setTab}/></div>
  <div className="flex-1 overflow-y-auto scrollthin p-4">
  {tab==='Goal'&&<div className="max-w-xl mx-auto pt-4"><div className="flex justify-center mb-3"><div className="w-12 h-12 rounded-[22%] flex items-center justify-center text-white text-2xl" style={{background:'linear-gradient(145deg,#7c5cd6,#7c5cd6bb)'}}>✦</div></div>
   <h2 className="text-xl font-semibold text-center mb-1">What should Fenestra AI do?</h2>
   <p className="text-sm text-center mb-4" style={{color:'var(--muted)'}}>Your goal is compiled into a typed FCL plan. Nothing runs without your approval, and never with unrestricted root.</p>
   <div className="flex gap-2"><input aria-label="AI goal" value={goal} onChange={e=>setGoal(e.target.value)} onKeyDown={e=>e.key==='Enter'&&doPlan(goal)} placeholder="Describe a goal… e.g. create a file ~/Documents/notes.txt with “hello”" className="field flex-1"/><button className="btn" disabled={busy} onClick={()=>doPlan(goal)}>{busy?'Working…':'Create plan'}</button></div>
   <div className="flex flex-wrap gap-2 mt-4 justify-center">{['system status','list processes','list files in Documents','set brightness to 60'].map(e=><button key={e} className="btn2 text-sm" onClick={()=>{setGoal(e);doPlan(e)}}>{e}</button>)}</div>
   <p className="text-xs text-center mt-4" style={{color:'var(--muted)'}}>The planner is deterministic and offline-capable. It asks instead of guessing when a value is missing, and never turns text into shell commands.</p></div>}
  {tab==='Plan'&&<div className="max-w-2xl mx-auto space-y-2">
   {err&&<div className="card p-3 text-sm" role="alert" style={{borderColor:'#e05252'}}>{err}</div>}
   {preview&&<><div className="card p-3"><div className="text-xs mb-1" style={{color:'var(--muted)'}}>Goal</div><div className="text-sm">{goal}</div></div>
    <div className="card p-3 font-mono text-xs overflow-x-auto scrollthin whitespace-pre" aria-label="Plan FCL">{fcl.split('\n').map((l,i)=><div key={i}>{l}</div>)}</div>
    {preview.commands.map((c,i)=>{const d=decisionLabel(c.decision);return <div key={i} className="card p-3 flex gap-3 items-start"><Tier r={c.command.risk}/><div className="flex-1 min-w-0"><div className="font-medium text-sm">{c.command.summary}</div><div className="text-xs font-mono">{c.fcl}</div><div className="text-xs mt-1" style={{color:'var(--muted)'}}>{c.data_flow.join(' · ')}</div></div><span className="text-xs shrink-0" style={{color:d.tone==='ok'?'#0e9f6e':d.tone==='warn'?'#e88a1d':'#e05252'}}>{d.text}</span></div>})}
    <div className="flex flex-wrap gap-2 pt-1"><button className="btn" disabled={busy} onClick={()=>run(preview.requires_approval>0)}>{preview.requires_approval>0?'Approve & run':'Run plan'}</button><button className="btn2" onClick={()=>{setTab('Goal');log('Plan rejected by user','Nothing executed')}}>Reject</button></div></>}
   {results.length>0&&<><div className="text-sm font-medium pt-2">Results</div>{results.map(r=><div key={r.index} className="card p-3"><div className="flex items-center gap-2"><span className="text-[11px] font-bold px-2 py-0.5 rounded-full" style={{background:r.state==='completed'?'#0e9f6e22':r.state==='denied'?'#e0525222':'#e88a1d22',color:r.state==='completed'?'#0e9f6e':r.state==='denied'?'#e05252':'#e88a1d'}}>{r.state.toUpperCase()}</span><span className="font-mono text-xs">{r.fcl}</span></div>{r.summary&&<div className="text-sm mt-1">{r.summary}</div>}{r.error&&<div className="text-xs mt-1" style={{color:'#e05252'}}>{r.error}</div>}{r.recovery&&<div className="text-xs mt-1" style={{color:'var(--muted)'}}>Recovery: {r.recovery}</div>}{r.data&&r.state==='completed'&&<pre className="text-[11px] mt-2 overflow-x-auto scrollthin whitespace-pre" style={{color:'var(--muted)'}}>{JSON.stringify(r.data,null,1).slice(0,1500)}</pre>}</div>)}</>}
   {!preview&&!err&&<p className="text-sm" style={{color:'var(--muted)'}}>No plan yet. Describe a goal in the Goal tab.</p>}</div>}
  {tab==='Permissions'&&<div className="max-w-2xl mx-auto space-y-2"><Row title="AI control" desc={stopped?'Stopped — no new commands will run':'Running — each capability below is scoped and revocable'} right={<button className={stopped?'btn':'btn2'} onClick={toggleStop}>{stopped?'Resume':'Stop AI control'}</button>}/>
   <p className="text-xs" style={{color:'var(--muted)'}}>Grants are per capability. “Auto R2” lets persistent-but-reversible actions run without a fresh approval; privileged or destructive actions (R3) always need approval and OS authorization. New scopes can be granted from the terminal with <code>fcl grant &lt;scope&gt;</code>.</p>
   {grants.map((g:any)=><Row key={g.scope} title={g.scope} desc={g.auto_approve_r2?'Observe + reversible + persistent actions':'Observe + reversible actions'} right={<button className="btn2 text-xs" onClick={()=>revoke(g.scope)}>Revoke</button>}/>)}
   {!grants.length&&<p className="text-sm" style={{color:'var(--muted)'}}>No grants. The AI can observe nothing until you grant a capability.</p>}</div>}
  {tab==='Memory'&&<div className="max-w-2xl mx-auto space-y-2"><p className="text-xs" style={{color:'var(--muted)'}}>Memory is local, scoped and yours: inspect, edit, export or delete it. Credentials are never stored.</p>
   <div className="flex gap-2"><input aria-label="New memory" className="field flex-1" placeholder="e.g. preferred browser is Firefox" value={newMem} onChange={e=>setNewMem(e.target.value)} onKeyDown={e=>e.key==='Enter'&&remember()}/><button className="btn" onClick={remember}>Remember</button></div>
   {memory.map((m:any)=><Row key={m.id} title={m.text} desc={`${m.scope} · ${m.kind} · retention ${m.retention_days} d`} right={<button aria-label={'Delete memory '+m.text} className="p-1.5 rounded hoverable" onClick={()=>forget(m.id)} style={{color:'#e05252'}}>✕</button>}/>)}
   {!memory.length&&<p className="text-sm" style={{color:'var(--muted)'}}>No memories stored.</p>}</div>}
  {tab==='Audit'&&<div className="max-w-2xl mx-auto space-y-2"><p className="text-xs" style={{color:'var(--muted)'}}>Actions taken from this desktop in this browser session. The durable audit log (no argument values) is at /var/log/fenestra/&lt;uid&gt;/audit.log.</p>{ctx.audit.map((a:any,i:number)=><Row key={i} title={a.what} desc={a.time+' · '+a.outcome}/>)}{!ctx.audit.length&&<p className="text-sm" style={{color:'var(--muted)'}}>Nothing has been requested yet.</p>}</div>}
  </div></div>}

/* ---------- Terminal: human shell + direct FCL console ---------- */
export function TerminalComp({ctx,initialTab,seed}:any){
 const[tab,setTab]=useState(initialTab||'Human Shell')
 useEffect(()=>{if(initialTab)setTab(initialTab)},[initialTab,seed])
 return <div className="flex flex-col h-full min-h-0"><div className="flex gap-1 px-3 pt-3"><Seg opts={['Human Shell','FCL Console']} val={tab} set={setTab}/></div>
  <div className="flex-1 min-h-0 p-2">{tab==='Human Shell'?<ShellPty/>:<FclConsole ctx={ctx} seed={seed}/>}</div></div>}

function ShellPty(){
 const ref=useRef<HTMLDivElement>(null)
 useEffect(()=>{const el=ref.current!;const term=new XTerm({cursorBlink:true,fontFamily:'"DejaVu Sans Mono","Noto Sans Mono",monospace',fontSize:13,theme:{background:'#10161d',foreground:'#e6edf3'}});const fit=new FitAddon();term.loadAddon(fit);term.open(el);fit.fit()
  const proto=location.protocol==='https:'?'wss':'ws';const ws=new WebSocket(`${proto}://${location.host}/ws/shell?token=${encodeURIComponent(api.token)}`)
  ws.onopen=()=>{term.write('\x1b[2J\x1b[H');term.focus()};ws.binaryType='arraybuffer'
  ws.onmessage=ev=>term.write(new Uint8Array(ev.data as ArrayBuffer));ws.onclose=()=>term.write('\r\n\x1b[0m[session closed]\r\n');ws.onerror=()=>term.write('\r\n\x1b[31m[terminal server unreachable]\x1b[0m\r\n')
  term.onData(d=>{if(ws.readyState===WebSocket.OPEN)ws.send(d)});term.onResize((cols,rows)=>{if(ws.readyState===WebSocket.OPEN)ws.send(JSON.stringify({resize:[cols,rows]}))})
  const ro=new ResizeObserver(()=>fit.fit());ro.observe(el)
  return()=>{ro.disconnect();ws.close();term.dispose()}},[])
 return <div aria-label="Terminal (human shell)" ref={ref} className="h-full w-full" style={{background:'#10161d',borderRadius:8,padding:4}}/>}

function FclConsole({ctx,seed}:any){
 const[fcl,setFcl]=useState(seed||'file list ~/Documents');const[approve,setApprove]=useState(false);const[out,setOut]=useState<ExecResult[]>([]);const[err,setErr]=useState('');const[busy,setBusy]=useState(false)
 useEffect(()=>{if(seed)setFcl(seed)},[seed])
 const run=async()=>{setBusy(true);setErr('');try{const r=await api.execute(fcl,approve,false);ctx.log('FCL console: '+fcl,r.ok?'Completed':'Stopped');if(r.execution)setOut(r.execution.results||[]);if(!r.ok){if(r.needs_approval)ctx.toast('FCL Console',r.needs_approval+' command(s) need approval; tick “approve” and run again.');setErr(r.errors||(r.needs_approval?'Approval required':''))}}catch(e:any){setErr(friendly(e))}finally{setBusy(false)}}
 return <div className="flex flex-col h-full"><div className="flex gap-2 p-2 flex-wrap"><input aria-label="FCL command" className="field flex-1 font-mono" value={fcl} onChange={e=>setFcl(e.target.value)} onKeyDown={e=>e.key==='Enter'&&run()} spellCheck={false} placeholder="e.g. system status"/><label className="flex items-center gap-2 text-xs"><Tgl label="Approve consequential commands" on={approve} onClick={()=>setApprove(!approve)}/>approve R2/R3</label><button className="btn" disabled={busy} onClick={run}>Run</button></div>
  {err&&<div className="mx-2 card p-2 text-xs" role="alert" style={{borderColor:'#e05252'}}>{err}</div>}
  <div className="flex-1 overflow-y-auto scrollthin p-2 space-y-2 font-mono text-xs">{out.map(r=><div key={r.index} className="card p-2"><span className="font-bold" style={{color:r.state==='completed'?'#0e9f6e':r.state==='denied'?'#e05252':'#e88a1d'}}>[{r.state.toUpperCase()}]</span> {r.fcl}{r.summary&&<div className="mt-1">{r.summary}</div>}{r.error&&<div style={{color:'#e05252'}}>{r.error}</div>}{r.data&&r.state==='completed'&&<pre className="mt-1 overflow-x-auto scrollthin whitespace-pre" style={{color:'var(--muted)'}}>{JSON.stringify(r.data,null,1).slice(0,2500)}</pre>}</div>)}
   {!out.length&&<div style={{color:'var(--muted)'}}>Direct FCL entry. Examples: system status · file list ~ · settings list · process list</div>}</div></div>}

/* ---------- Task Manager ---------- */
export function TaskMgr({ctx}:any){
 const[procs,setProcs]=useState<any[]>([]);const[sys,setSys]=useState<any>(null);const[err,setErr]=useState('');const[sel,setSel]=useState<number|null>(null);const[sort,setSort]=useState<'pid'|'mem'|'name'>('pid')
 const load=async()=>{try{const [p,s]=await Promise.all([query<any>('process list'),query<any>('system status')]);setProcs(p.processes||[]);setSys(s);setErr('')}catch(e:any){setErr(friendly(e))}}
 useEffect(()=>{load();const t=setInterval(load,5000);return()=>clearInterval(t)},[])
 const kill=async(pid:number)=>{if(!confirm(`Terminate process ${pid}? This needs your approval and OS authorization.`))return;const r=await act(`process kill ${pid}`);ctx.toast('Task Manager',r.ok?r.summary:('Could not terminate: '+r.summary));load()}
 const list=[...procs].sort((a,b)=>sort==='mem'?(b.rss_bytes||0)-(a.rss_bytes||0):sort==='name'?a.name.localeCompare(b.name):(a.pid||0)-(b.pid||0))
 const totalMem=sys?.memory?.total_bytes||1
 return <div className="flex flex-col h-full min-h-0"><div className="grid grid-cols-3 gap-2 p-3">
  {[['Memory',sys?.memory?.used_bytes||0,totalMem,`${fmtBytes(sys?.memory?.used_bytes)} / ${fmtBytes(totalMem)}`],['CPU',0,1,`${sys?.cpu_count||'?'} cores · load ${sys?.load?.one??'?'}`],['Uptime',0,1,`${Math.floor((sys?.uptime_seconds||0)/60)} min`]].map((b,i)=><div key={i} className="card p-3"><div className="text-xs" style={{color:'var(--muted)'}}>{b[0]}</div><div className="h-2 rounded-full mt-1" style={{background:'var(--hover)'}}><div className="h-full rounded-full" style={{width:(i===0?Math.round(100*b[1]/b[2]):i===1?Math.min(100,Math.round(100*(sys?.load?.one||0)/(sys?.cpu_count||1))):100)+'%',background:'var(--accent)'}}/></div><div className="text-xs mt-1">{b[3]}</div></div>)}</div>
  {err&&<div className="mx-3"><ErrBox msg={err} retry={load}/></div>}
  <div className="flex-1 overflow-auto scrollthin px-3 pb-3"><table className="w-full text-sm"><thead><tr className="text-left text-xs" style={{color:'var(--muted)'}}><th className="py-1"><button className="hoverable rounded px-1" onClick={()=>setSort('name')}>Name{sort==='name'?' ▾':''}</button></th><th className="py-1"><button className="hoverable rounded px-1" onClick={()=>setSort('pid')}>PID{sort==='pid'?' ▾':''}</button></th><th className="py-1">State</th><th className="py-1 text-right"><button className="hoverable rounded px-1" onClick={()=>setSort('mem')}>Memory{sort==='mem'?' ▾':''}</button></th><th className="py-1"/></tr></thead>
   <tbody>{list.slice(0,300).map(p=><tr key={p.pid} className="hoverable" style={{background:sel===p.pid?'var(--hover)':undefined}} onClick={()=>setSel(p.pid)}><td className="py-1">{p.name}</td><td className="font-mono text-xs">{p.pid}</td><td className="font-mono text-xs">{p.state}</td><td className="text-right font-mono text-xs">{fmtBytes(p.rss_bytes)}</td><td className="text-right"><button className="text-xs px-2 py-0.5 rounded hoverable" disabled={sel!==p.pid} onClick={()=>kill(p.pid)}>End task</button></td></tr>)}</tbody></table>
   {!list.length&&!err&&<Loading what="Reading processes"/>}</div></div>}

/* ---------- Notepad (real files) ---------- */
export function Notepad({ctx,seedPath}:any){
 const[text,setText]=useState('');const[path,setPath]=useState(seedPath||'~/Documents/notes.txt');const[size,setSize]=useState(15);const[dirty,setDirty]=useState(false);const[status,setStatus]=useState('')
 const openFile=async(p=path)=>{try{const d=await query<any>(`file read ${p}`);setText(d.content);setPath(p);setDirty(false);setStatus(`Opened ${d.path} (${d.size_bytes} bytes)`)}catch(e:any){setStatus(String(friendly(e)));ctx.toast('Notepad',String(friendly(e)))}}
 useEffect(()=>{if(seedPath)openFile(seedPath)},[seedPath])
 const save=async()=>{const r=await act(`file write ${path} ${JSON.stringify(text)}`);if(r.ok){setDirty(false);setStatus(r.summary)}else setStatus(r.summary);ctx.log('Notepad save '+path,r.ok?'Completed':'Stopped')}
 return <div className="flex flex-col h-full min-h-0"><div className="flex items-center gap-2 px-3 py-2 flex-wrap text-sm" style={{borderBottom:'1px solid var(--line)'}}>
  <input aria-label="File path" className="field font-mono text-xs" style={{maxWidth:320}} value={path} onChange={e=>setPath(e.target.value)} spellCheck={false}/>
  <button className="px-2 py-1 rounded hoverable" onClick={()=>openFile()}>Open</button><button className="px-2 py-1 rounded hoverable" onClick={save}>{dirty?'Save *':'Save'}</button>
  <button className="px-2 py-1 rounded hoverable" onClick={()=>{setText('');setDirty(true);setStatus('')}}>New</button>
  <span className="flex items-center gap-1 ml-2">Text size<input aria-label="Text size" type="range" min={12} max={24} value={size} onChange={e=>setSize(+e.target.value)}/></span>
  <span className="flex-1 text-right text-xs" style={{color:'var(--muted)'}}>{status||`${text.trim()?text.trim().split(/\s+/).length:0} words · ${text.length} characters`}</span></div>
  <textarea aria-label="Notepad text" value={text} onChange={e=>{setText(e.target.value);setDirty(true)}} className="flex-1 p-4 outline-none resize-none bg-transparent scrollthin" style={{fontSize:size}} placeholder="Open a file or start typing, then Save. Files stay inside your home folder."/></div>}

/* ---------- File Explorer (real directory listings) ---------- */
export function Explorer({ctx,pathSeed}:any){
 const[path,setPath]=useState(pathSeed||'~');const[entries,setEntries]=useState<any[]|null>(null);const[err,setErr]=useState('');const[sel,setSel]=useState<string|null>(null);const[hist,setHist]=useState<string[]>([]);const[ver,setVer]=useState(0)
 const go=async(p:string,remember=true)=>{setErr('');setEntries(null);if(remember)setHist(h=>[...h,path]);setPath(p);try{const d=await query<any>(`file list ${p}`);setEntries(d.entries||[])}catch(e:any){setEntries(null);setErr(String(friendly(e)))}}
 useEffect(()=>{go(pathSeed||'~',false)},[pathSeed,ver])
 const up=()=>{const p=path==='~'?'~':path.split('/').slice(0,-1).join('/')||'~';go(p||'~')}
 const quick=[['Home','~'],['Desktop','~/Desktop'],['Documents','~/Documents'],['Downloads','~/Downloads'],['Pictures','~/Pictures']]
 const openEntry=(e:any)=>{if(e.kind==='directory')go(e.path);else if(/\.(txt|md|log|conf|json|csv|sh|toml|yaml|yml|rs|py|c|js|ts|html|css)$/i.test(e.name)||e.size_bytes<65536)ctx.openFile(e.path);else ctx.toast('Files',`No viewer for ${e.name} in this desktop. Open it from the terminal.`)}
 return <div className="flex h-full min-h-0"><div className="w-40 shrink-0 p-2 space-y-0.5 text-sm" style={{borderRight:'1px solid var(--line)'}}>{quick.map(q=><button key={q[0]} className="w-full text-left px-2 py-1 rounded hoverable" onClick={()=>go(q[1])}>{q[0]}</button>)}
  <div className="pt-3 text-xs px-2" style={{color:'var(--muted)'}}>Double-click a text file to open it in Notepad.</div></div>
  <div className="flex-1 flex flex-col min-w-0"><div className="flex items-center gap-1 px-2 py-1.5 text-sm" style={{borderBottom:'1px solid var(--line)'}}><button aria-label="Up" className="px-1.5 py-0.5 rounded hoverable" onClick={up}>↑</button>{hist.length>0&&<button aria-label="Back" className="px-1.5 py-0.5 rounded hoverable" onClick={()=>{const h=[...hist];const p=h.pop()||'~';setHist(h);go(p,false)}}>←</button>}<span className="font-mono text-xs truncate">{path}</span><span className="flex-1"/>{entries&&<span className="text-xs" style={{color:'var(--muted)'}}>{entries.length} items</span>}<button aria-label="Refresh folder" className="p-1 rounded hoverable" onClick={()=>setVer(v=>v+1)}><RefreshCw size={13}/></button></div>
   <div className="flex-1 overflow-y-auto scrollthin p-2">{err&&<ErrBox msg={err} retry={()=>go(path,false)}/>}
    {entries&&<div className="grid gap-1" style={{gridTemplateColumns:'repeat(auto-fill,minmax(190px,1fr))'}}>{entries.map((e,i)=><div key={i} role="button" tabIndex={0} aria-label={e.name} className="card flex items-center gap-2 px-2 py-1.5 cursor-pointer" style={{background:sel===e.name?'var(--hover)':undefined}} onClick={()=>setSel(e.name)} onKeyDown={ev=>{if(ev.key==='Enter')openEntry(e)}} onDoubleClick={()=>openEntry(e)}>
      <span className="text-lg">{e.kind==='directory'?'📁':/\.(png|jpg|jpeg|webp|gif)$/i.test(e.name)?'🖼️':/\.(txt|md|log)$/i.test(e.name)?'📄':/\.(mp3|wav|ogg)$/i.test(e.name)?'🎵':/\.(mp4|mkv|webm)$/i.test(e.name)?'🎬':e.kind==='symlink'?'↪️':'📄'}</span>
      <div className="min-w-0"><div className="text-sm truncate">{e.name}</div><div className="text-[11px]" style={{color:'var(--muted)'}}>{e.kind==='directory'?e.kind:fmtBytes(e.size_bytes)}</div></div></div>)}</div>}
    {entries&&entries.length===0&&<p className="text-sm p-3" style={{color:'var(--muted)'}}>This folder is empty.</p>}
    {!entries&&!err&&<Loading what="Reading folder"/>}</div></div></div>}

/* ---------- Settings: every value below comes from the system ---------- */
export const SETTINGS_PAGES=[['home','Home','HomeIcon'],['appearance','Appearance','Palette'],['display','Display','Monitor'],['network','Network','NetworkIcon'],['power','Power','BatteryIcon'],['ai','AI & FCL','Sparkles'],['updates','Updates','RefreshCw'],['services','Services','Wrench'],['about','About','Info'],['accessibility','Accessibility','Accessibility']]
function useQuery<T=any>(fcl:string,deps:any[]=[]):{data:T|null;err:string;reload:()=>void}{const[data,setData]=useState<T|null>(null);const[err,setErr]=useState('');const[n,setN]=useState(0)
 useEffect(()=>{let alive=true;setErr('');query<T>(fcl).then(d=>{if(alive)setData(d)}).catch(e=>{if(alive)setErr(friendly(e))});return()=>{alive=false}},[fcl,n,...deps]);return{data,err,reload:()=>setN(x=>x+1)}}
const KV=({data,skip=[]}:{data:any;skip?:string[]})=><div className="card divide-y" style={{borderColor:'var(--line)'}}>{Object.entries(data||{}).filter(([k])=>!skip.includes(k)).map(([k,v])=><div key={k} className="flex gap-3 px-4 py-2 text-sm"><span className="w-44 shrink-0 font-mono text-xs" style={{color:'var(--muted)'}}>{k}</span><span className="flex-1 font-mono text-xs [overflow-wrap:anywhere]">{typeof v==='object'?JSON.stringify(v):String(v)}</span></div>)}</div>

export function SettingsComp({ctx}:any){
 const page=ctx.settingsNav.page||'home'
 const nav=SETTINGS_PAGES
 const body=(p:string)=>{switch(p){
  case 'appearance':return <Appearance ctx={ctx}/>
  case 'display':return <Display/>
  case 'network':return <Network/>
  case 'power':return <Power/>
  case 'ai':return <AiSettings ctx={ctx}/>
  case 'updates':return <Updates/>
  case 'services':return <Services ctx={ctx}/>
  case 'about':return <About/>
  case 'accessibility':return <Accessibility ctx={ctx}/>
  default:return <div className="space-y-2">{nav.filter(n=>n[0]!=='home').map(n=><Row key={n[0]} title={n[1]} onClick={()=>ctx.openSettings(n[0])}/>)}</div>}}
 return <div className="flex h-full min-h-0"><nav aria-label="Settings sections" className="w-44 shrink-0 p-2 space-y-0.5 text-sm overflow-y-auto scrollthin" style={{borderRight:'1px solid var(--line)'}}>{nav.map(n=><button key={n[0]} aria-current={page===n[0]?'page':undefined} className="w-full text-left px-3 py-1.5 rounded-lg hoverable" style={page===n[0]?{background:'var(--hover)',fontWeight:600}:{}} onClick={()=>ctx.openSettings(n[0])}>{n[1]}</button>)}</nav>
  <div className="flex-1 min-w-0 overflow-y-auto scrollthin p-4"><h2 className="text-lg font-semibold mb-3">{nav.find(n=>n[0]===page)?.[1]}</h2>{body(page)}</div></div>}

function Appearance({ctx}:any){const p=ctx.prefs
 return <div className="max-w-xl space-y-3">
  <Row title="Theme mode" desc="Light or dark surfaces for this desktop"/><Seg opts={['Light','Dark']} val={p.theme==='dark'?'Dark':'Light'} set={(v:string)=>ctx.setPref('theme',v.toLowerCase())}/>
  <Row title="Accent colour" desc="Used for buttons, focus rings and selection"/><div className="flex gap-2 flex-wrap">{['#0f7bd7','#7c5cd6','#0e9f6e','#e05252','#e88a1d','#d64f9e','#1593a2','#546e7a'].map(c=><button key={c} aria-label={'Accent '+c} aria-pressed={p.accent===c} className="w-8 h-8 rounded-full border-2" style={{background:c,borderColor:p.accent===c?'var(--text)':'transparent'}} onClick={()=>ctx.setPref('accent',c)}/>)}</div>
  <Row title="Background" desc="Fenestra Bloom artwork or a gradient"/><div className="grid grid-cols-3 gap-2">{[['wallpaper','Fenestra Bloom'],['dusk','Dusk'],['meadow','Meadow'],['slate','Slate'],['sand','Sand']].map(([k,l])=><button key={k} aria-label={'Background '+l} aria-pressed={p.bg===k} className="rounded-lg overflow-hidden border-2 text-xs" style={{borderColor:p.bg===k?'var(--accent)':'transparent',height:56,background:k==='wallpaper'?`url(${wallpaperUrl()}) center/cover`:gradient(k)}}><span className="block px-2 py-1 mt-9" style={{background:'rgba(0,0,0,.45)',color:'#fff'}}>{l}</span></button>)}</div>
  <Row title="Taskbar alignment"/><Seg opts={['Center','Left']} val={p.taskAlign} set={(v:string)=>ctx.setPref('taskAlign',v)}/>
  <p className="text-xs" style={{color:'var(--muted)'}}>These preferences apply to the Fenestra web desktop and are kept in this browser only.</p></div>}
let _wallpaper=''
export function setWallpaper(url:string){_wallpaper=url}
const wallpaperUrl=()=>_wallpaper
export const gradient=(k:string)=>({dusk:'linear-gradient(135deg,#1b2a6b,#7c3aed 55%,#ec4899)',meadow:'linear-gradient(150deg,#065f46,#10b981 55%,#a3e635)',slate:'linear-gradient(150deg,#0f172a,#334155 60%,#647b8b)',sand:'linear-gradient(150deg,#92400e,#f59e0b 55%,#fde68a)'} as any)[k]||'#333'

function Display(){const{data,err,reload}=useQuery('power status');const[msg,setMsg]=useState('')
 const bl=data?.backlights?.[0]
 const[busy,setBusy]=useState(false)
 const setBrightness=async(v:number)=>{setBusy(true);const r=await act(`power brightness_set ${v}`);setMsg(r.ok?r.summary:`${r.summary} — grant “power:control” from the terminal (fcl grant power:control) if you want the AI plane to change it.`);setBusy(false);reload()}
 return <div className="max-w-xl space-y-3">{err&&<ErrBox msg={err} retry={reload}/>}
  {data&&!bl&&<Row title="Brightness" desc="This system has no controllable backlight (desktop, server or emulator). Nothing to adjust."/>}
  {data&&bl&&<div className="card p-4"><div className="text-sm font-medium">Brightness · {bl}</div><div className="text-xs mb-2" style={{color:'var(--muted)'}}>Changing it is a privileged action (R3): it needs the power:control grant and your approval.</div><input aria-label="Brightness" type="range" min={0} max={100} value={Math.round(100*(Number(bl.brightness||bl.actual_brightness||0))/(Number(bl.max)||100))} disabled={busy} onChange={e=>setBrightness(+e.target.value)} className="w-full"/>{msg&&<div className="text-xs mt-2">{msg}</div>}</div>}
  {data&&<Row title="Sleep states supported" desc={(data.sleep_states||[]).join(', ')||'none'}/>}
  <Row title="Night light" desc="Warm tint for this screen only"/><NightToggle/></div>}
function NightToggle(){const[on,setOn]=useState(localStorage.getItem('fenestra.night')==='1');useEffect(()=>{document.documentElement.dataset.night=on?'1':'';localStorage.setItem('fenestra.night',on?'1':'0')},[on]);return <Tgl label="Night light" on={on} onClick={()=>setOn(!on)}/>}

function Network(){const s=useQuery('network status');const l=useQuery('network list');const[msg,setMsg]=useState('');const[busy,setBusy]=useState(false)
 const doAct=async(fcl:string)=>{if(!confirm(`Run “${fcl}”? This needs your approval.`))return;setBusy(true);const r=await act(fcl);setMsg(r.ok?r.summary:`${r.summary}`);setBusy(false);s.reload();l.reload()}
 return <div className="max-w-2xl space-y-3">{s.err&&<ErrBox msg={s.err} retry={s.reload}/>}{l.err&&<ErrBox msg={l.err} retry={l.reload}/>}
  {s.data&&<><Row title={s.data.manager==='NetworkManager'?'Managed by NetworkManager':'NetworkManager not reachable'} desc={s.data.nmcli_error?('nmcli: '+s.data.nmcli_error):undefined}/><KV data={s.data} skip={['manager','nmcli_error']}/></>}
  {l.data&&<><div className="text-sm font-medium">Connection profiles</div>{(l.data.connections||[]).map((c:any,i:number)=><Row key={i} title={c.name} desc={`${c.type||''}${c.device?' · '+c.device:''}`}/>)}
   <div className="flex gap-2 flex-wrap pt-1"><button className="btn2 text-sm" disabled={busy} onClick={()=>doAct('network wifi scan')}>Scan Wi-Fi (R1)</button><button className="btn2 text-sm" disabled={busy} onClick={()=>doAct('network disconnect')}>Disconnect (R3)</button><button className="btn2 text-sm" disabled={busy} onClick={()=>doAct('network connect')}>Connect (R3)</button></div>{msg&&<div className="text-xs">{msg}</div>}
   <p className="text-xs" style={{color:'var(--muted)'}}>Wi-Fi, VPN and profile changes are typed FCL commands; the broker decides whether each one may run.</p></>}
  {!s.data&&!s.err&&<Loading what="Reading network state"/>}</div>}

function Power(){const{data,err,reload}=useQuery('power status');const[msg,setMsg]=useState('');const[busy,setBusy]=useState(false)
 const doAct=async(fcl:string)=>{if(!confirm(`Run “${fcl}”? This is a privileged action that needs your approval and OS authorization.`))return;setBusy(true);const r=await act(fcl);setMsg(r.ok?r.summary:`${r.summary}`);setBusy(false);reload()}
 return <div className="max-w-xl space-y-3">{err&&<ErrBox msg={err} retry={reload}/>}{data&&<><Row title="Power source" desc={data.on_battery?'On battery':'On mains power (no discharging battery reported)'}/><Row title="Lid switch present" desc={data.lid_switch?'yes':'no'}/><Row title="Sleep states" desc={(data.sleep_states||[]).join(', ')||'none'}/>{(data.supplies||[]).length>0&&<KV data={{supplies:data.supplies}}/>}</>}
  <div className="text-sm font-medium pt-2">Power actions</div><div className="flex gap-2 flex-wrap"><button className="btn2 text-sm" disabled={busy} onClick={()=>doAct('power suspend')}>Suspend</button><button className="btn2 text-sm" disabled={busy} onClick={()=>doAct('power hibernate')}>Hibernate</button><button className="btn2 text-sm" disabled={busy} onClick={()=>doAct('power reboot')}>Restart</button><button className="btn2 text-sm" disabled={busy} onClick={()=>doAct('power shutdown')}>Shut down</button></div>
  {msg&&<div className="card p-3 text-sm" role="status">{msg}</div>}<p className="text-xs" style={{color:'var(--muted)'}}>Each action is R3: denied unless the power:control grant exists, then needs a fresh approval and the privileged helper.</p></div>}

function AiSettings({ctx}:any){const[status,setStatus]=useState<any>(null);const[grants,setGrants]=useState<any[]>([]);const[err,setErr]=useState('')
 const load=async()=>{try{const [s,g]=await Promise.all([api.proxy('status'),api.proxy('grants')]);setStatus(s);setGrants(g.grants||[]);setErr('')}catch(e:any){setErr(friendly(e))}}
 useEffect(()=>{load()},[])
 return <div className="max-w-xl space-y-3">{err&&<ErrBox msg={err} retry={load}/>}
  <Row title="AI control plane" desc={status?(status.stopped?'Stopped by the user':'Running'):'…'} right={<button className="btn2 text-sm" onClick={()=>ctx.openAi('Permissions')}>Open permissions</button>}/>
  {status&&<Row title="Privileged helper" desc={status.helper_available?'Installed; reachable only after grant + approval':'Not available — privileged actions will report themselves unsupported'}/>}
  {status&&<Row title="Command catalogue" desc={`${status.catalogue_version? 'version '+status.catalogue_version:''} · ${status.adapters?.length||0} adapters · ${status.pending_approvals||0} pending approval(s)`}/>}
  <Row title="Memory" desc="Inspect, add or forget what the assistant remembers" right={<button className="btn2 text-sm" onClick={()=>ctx.openAi('Memory')}>Open memory</button>}/>
  <div className="text-sm font-medium pt-1">Grants ({grants.length})</div>{grants.map((g:any)=><Row key={g.scope} title={g.scope} desc={g.auto_approve_r2?'Auto-approves reversible (R2) actions':'Needs approval for R2 actions'}/>)}</div>}

function Updates(){const{data,err,reload}=useQuery('update check');const[busy,setBusy]=useState(false);const[msg,setMsg]=useState('')
 const apply=async()=>{if(!confirm('Install all available updates? This runs apt upgrade through the privileged helper and needs your approval.'))return;setBusy(true);const r=await act('update apply');setMsg(r.ok?r.summary:r.summary);setBusy(false);reload()}
 const up=data?.upgradable||[]
 return <div className="max-w-xl space-y-3">{err&&<ErrBox msg={err} retry={reload}/>}{data&&<><Row title={up.length?`${up.length} package(s) can be upgraded`:'Up to date'} desc={data.lists_updated_unix?`Package lists last refreshed ${new Date(data.lists_updated_unix*1000).toLocaleString()}`:'Package list time unknown'}/>{up.length>0&&<div className="card p-3 text-xs font-mono max-h-48 overflow-auto scrollthin">{up.slice(0,200).map((u:any,i:number)=><div key={i}>{typeof u==='string'?u:JSON.stringify(u)}</div>)}</div>}
  <div className="flex gap-2"><button className="btn2 text-sm" onClick={reload}>Check again</button><button className="btn text-sm" disabled={busy||!up.length} onClick={apply}>Install updates (R3)</button></div>{msg&&<div className="card p-3 text-sm" role="status">{msg}</div>}
  <p className="text-xs" style={{color:'var(--muted)'}}>Updates come from the Ubuntu archive configured in /etc/apt/sources.list.d. Security updates are applied only with your approval.</p></>}</div>}

function Services({ctx}:any){const{data,err,reload}=useQuery('service list');const[busy,setBusy]=useState(false);const[msg,setMsg]=useState('')
 const doAct=async(fcl:string)=>{if(!confirm(`Run “${fcl}”? This needs your approval.`))return;setBusy(true);const r=await act(fcl);setMsg(r.ok?r.summary:r.summary);setBusy(false);reload()}
 const list=data?.services||data?.units||[]
 return <div className="max-w-2xl space-y-3">{err&&<ErrBox msg={err} retry={reload}/>} {msg&&<div className="card p-3 text-sm" role="status">{msg}</div>}
  {list.length>0?<table className="w-full text-sm"><thead><tr className="text-left text-xs" style={{color:'var(--muted)'}}><th className="py-1">Unit</th><th className="py-1">State</th><th className="py-1"/></tr></thead><tbody>{list.slice(0,150).map((s:any,i:number)=><tr key={i} className="hoverable"><td className="py-1 font-mono text-xs">{s.unit||s.name}</td><td className="py-1 text-xs">{s.state||s.active||s.sub}</td><td className="py-1 text-right space-x-1">{(s.state||s.active)==='active'?<><button className="text-xs px-2 py-0.5 rounded hoverable" disabled={busy} onClick={()=>doAct(`service restart ${s.unit||s.name}`)}>Restart</button><button className="text-xs px-2 py-0.5 rounded hoverable" disabled={busy} onClick={()=>doAct(`service stop ${s.unit||s.name}`)}>Stop</button></>:<button className="text-xs px-2 py-0.5 rounded hoverable" disabled={busy} onClick={()=>doAct(`service start ${s.unit||s.name}`)}>Start</button>}</td></tr>)}</tbody></table>:<KV data={data}/>}
  {!list.length&&!data&&!err&&<Loading what="Reading services"/>}</div>}

function About(){const info=useQuery('system info');const me=useQuery('user whoami');const users=useQuery('user list')
 return <div className="max-w-xl space-y-3">{info.err&&<ErrBox msg={info.err} retry={info.reload}/>}
  {info.data&&<><KV data={info.data.os?{...info.data.os}:info.data} skip={['pretty_name']}/>{info.data.os?.pretty_name&&<Row title="Product" desc={info.data.os.pretty_name}/>}{info.data.uname&&<KV data={{uname:info.data.uname}}/>}</>}
  {me.data&&<Row title="Signed in to the AI control plane as" desc={`${me.data.name} · home ${me.data.home} · uid ${me.data.uid}`}/>}
  {users.data&&<Row title="Accounts on this system" desc={(users.data.users||[]).map((u:any)=>u.name).join(', ')}/>}
  <p className="text-xs" style={{color:'var(--muted)'}}>Fenestra combines the Ubuntu 26.04 LTS user space and Linux kernel with the Fenestra control plane. Third-party components keep their own licences.</p></div>}

function Accessibility({ctx}:any){const p=ctx.prefs
 return <div className="max-w-xl space-y-3"><Row title="Text size" desc={`${p.fontScale}% of the base size`}/><input aria-label="Text size" type="range" min={85} max={150} step={5} value={p.fontScale} onChange={e=>ctx.setPref('fontScale',+e.target.value)} className="w-full"/>
  <Row title="Reduce motion" desc="Disables window and flyout animations" right={<Tgl label="Reduce motion" on={p.reduceMotion} onClick={()=>ctx.setPref('reduceMotion',!p.reduceMotion)}/>}/>
  <Row title="Transparency effects" desc="Acrylic blur on windows and flyouts" right={<Tgl label="Transparency effects" on={p.transparency} onClick={()=>ctx.setPref('transparency',!p.transparency)}/>}/>
  <Row title="Keyboard use" desc="Every control is reachable with Tab; the focus ring is always visible. Escape closes flyouts."/><NightToggleRow/></div>}
function NightToggleRow(){return <Row title="Night light" desc="Warm tint for this screen only" right={<NightToggle/>}/>}

/* ---------- Calculator: a small explicit evaluator, no eval() ---------- */
export function Calc(){
 const[expr,setExpr]=useState('');const[result,setResult]=useState('')
 const evalExpr=(s:string):string=>{const toks=s.match(/\d+\.?\d*|[+\-*/()]/g)||[];if(!toks.length||toks.join('')!==s.replace(/\s+/g,''))return'Error'
  const vals:number[]=[],ops:string[]=[];const prec=(o:string)=>(o==='*'||o==='/')?2:(o==='+'||o==='-')?1:0
  const apply=()=>{const o=ops.pop()!,b=vals.pop()!,a=vals.pop()!;vals.push(o==='+'?a+b:o==='-'?a-b:o==='*'?a*b:b===0?NaN:a/b)}
  for(const t of toks){if(/^[\d.]/.test(t))vals.push(parseFloat(t));else if(t==='(')ops.push(t);else if(t===')'){while(ops.length&&ops[ops.length-1]!=='(')apply();ops.pop()}else{while(ops.length&&prec(ops[ops.length-1])>=prec(t))apply();ops.push(t)}}
  while(ops.length)apply();return vals.length===1&&isFinite(vals[0])?String(Math.round(vals[0]*1e10)/1e10):'Error'}
 const press=(k:string)=>{if(k==='C'){setExpr('');setResult('')}else if(k==='⌫')setExpr(expr.slice(0,-1));else if(k==='=')setResult(expr.trim()?evalExpr(expr):'');else setExpr(expr+k)}
 return <div className="flex flex-col h-full p-4 max-w-sm mx-auto w-full"><div className="text-right py-4 min-h-[96px]"><div className="text-lg break-all" style={{color:'var(--muted)'}}>{expr||'0'}</div><div className="text-4xl font-semibold break-all" aria-live="polite">{result}</div></div>
  <div className="grid grid-cols-4 gap-1.5 flex-1">{['C','(',')','⌫','7','8','9','/','4','5','6','*','1','2','3','-','0','.','=','+'].map(k=>
   <button key={k} aria-label={'Calculator '+k} onClick={()=>press(k)} className="rounded-lg text-lg font-medium hoverable min-h-[44px]" style={k==='='?{background:'var(--accent)',color:'#fff'}:{background:'var(--card)',border:'1px solid var(--line)'}}>{k==='*'?'×':k==='/'?'÷':k}</button>)}</div></div>}

/* ---------- Clock: real time zones through Intl, stopwatch, timer ---------- */
const ZONES:[string,string][]=[['Local',''],['London','Europe/London'],['New York','America/New_York'],['Tokyo','Asia/Tokyo'],['Sydney','Australia/Sydney'],['UTC','UTC']]
export function ClockApp({ctx}:any){const[tab,setTab]=useState('World clock');const[sw,setSw]=useState(0);const[run,setRun]=useState(false);const[,force]=useState(0)
 useEffect(()=>{if(!run)return;const t=setInterval(()=>setSw(s=>s+1),1000);return()=>clearInterval(t)},[run])
 useEffect(()=>{const t=setInterval(()=>force(x=>x+1),30000);return()=>clearInterval(t)},[])
 return <div className="p-4 overflow-y-auto scrollthin h-full"><Seg opts={['World clock','Stopwatch','Timer']} val={tab} set={setTab}/>
  {tab==='World clock'&&<div className="space-y-2 mt-4 max-w-md">{ZONES.map(([c,z])=>{const d=new Date();const time=z?new Intl.DateTimeFormat([],{hour:'2-digit',minute:'2-digit',timeZone:z}).format(d):d.toLocaleTimeString([],{hour:'2-digit',minute:'2-digit'});return <Row key={c} title={c} desc={z||d.toLocaleDateString(undefined,{weekday:'long'})} right={<span className="text-xl font-light tabular-nums">{time}</span>}/>})}</div>}
  {tab==='Stopwatch'&&<div className="text-center pt-10"><div className="text-6xl font-light tabular-nums">{String(Math.floor(sw/60)).padStart(2,'0')}:{String(sw%60).padStart(2,'0')}</div>
   <div className="flex gap-2 justify-center mt-5"><button className="btn" onClick={()=>setRun(!run)}>{run?'Pause':'Start'}</button><button className="btn2" onClick={()=>{setSw(0);setRun(false)}}>Reset</button></div></div>}
  {tab==='Timer'&&<Timer ctx={ctx}/>}</div>}
function Timer({ctx}:any){const[mins,setMins]=useState(5);const[left,setLeft]=useState<number|null>(null)
 useEffect(()=>{if(left===null||left<=0)return;const t=setTimeout(()=>setLeft(left-1),1000);if(left===1)ctx.toast('Clock','Timer finished');return()=>clearTimeout(t)},[left])
 return <div className="text-center pt-8"><div className="text-6xl font-light tabular-nums">{left===null?mins+':00':Math.floor(left/60)+':'+String(left%60).padStart(2,'0')}</div>
  <div className="flex gap-2 justify-center mt-5 flex-wrap">{[1,5,10,25].map(m=><button key={m} className="btn2" onClick={()=>{setMins(m);setLeft(null)}}>{m} min</button>)}
  <button className="btn" onClick={()=>setLeft(left===null?mins*60:null)}>{left===null?'Start':'Cancel'}</button></div></div>}

/* ---------- Calendar: a real month grid; notes stay in this browser ---------- */
export function CalendarApp(){const today=new Date();const[ym,setYm]=useState({y:today.getFullYear(),m:today.getMonth()});const[sel,setSel]=useState<string>(dateKey(today));const[notes,setNotes]=useState<Record<string,string>>(()=>JSON.parse(localStorage.getItem('fenestra.calendar')||'{}'))
 const first=new Date(ym.y,ym.m,1).getDay(),days=new Date(ym.y,ym.m+1,0).getDate()
 const save=(k:string,v:string)=>{const n={...notes};if(v.trim())n[k]=v;else delete n[k];setNotes(n);localStorage.setItem('fenestra.calendar',JSON.stringify(n))}
 const shift=(d:number)=>setYm(({y,m})=>{const dt=new Date(y,m+d,1);return{y:dt.getFullYear(),m:dt.getMonth()}})
 return <div className="flex flex-col sm:flex-row h-full min-h-0"><div className="flex-1 p-4 overflow-y-auto scrollthin min-w-0">
  <div className="flex items-center gap-2 mb-3"><h2 className="text-lg font-semibold flex-1">{new Date(ym.y,ym.m,1).toLocaleDateString(undefined,{month:'long',year:'numeric'})}</h2><button aria-label="Previous month" className="p-1.5 rounded hoverable" onClick={()=>shift(-1)}>‹</button><button className="btn2 !py-1 text-xs" onClick={()=>{setYm({y:today.getFullYear(),m:today.getMonth()});setSel(dateKey(today))}}>Today</button><button aria-label="Next month" className="p-1.5 rounded hoverable" onClick={()=>shift(1)}>›</button></div>
  <div className="grid grid-cols-7 gap-1 text-center text-xs mb-1" style={{color:'var(--muted)'}}>{['Su','Mo','Tu','We','Th','Fr','Sa'].map(d=><span key={d}>{d}</span>)}</div>
  <div className="grid grid-cols-7 gap-1">{Array.from({length:first}).map((_,i)=><span key={'e'+i}/>)}
   {Array.from({length:days}).map((_,i)=>{const d=i+1,k=dateKey(new Date(ym.y,ym.m,d));const isToday=k===dateKey(today);return <button key={d} aria-label={new Date(ym.y,ym.m,d).toDateString()+(notes[k]?' · has note':'')} onClick={()=>setSel(k)} className="aspect-square rounded-lg text-sm hoverable relative" style={k===sel?{background:'var(--accent)',color:'#fff',fontWeight:700}:isToday?{outline:'1px solid var(--accent)'}:{}}>{d}{notes[k]&&<span className="absolute bottom-1 left-1/2 -translate-x-1/2 w-1.5 h-1.5 rounded-full" style={{background:k===sel?'#fff':'var(--accent)'}}/>}</button>})}</div></div>
  <aside className="sm:w-64 shrink-0 p-4 flex flex-col" style={{borderTop:'1px solid var(--line)'}}><div className="font-semibold text-sm mb-2">{sel?new Date(sel+'T12:00').toLocaleDateString(undefined,{weekday:'long',month:'long',day:'numeric'}):''}</div>
   <textarea aria-label="Note for selected day" className="field flex-1 min-h-[120px] resize-none" defaultValue={notes[sel]||''} key={sel} placeholder="Add a note for this day (kept in this browser)" onBlur={e=>save(sel,e.target.value)}/></aside></div>}
const dateKey=(d:Date)=>`${d.getFullYear()}-${String(d.getMonth()+1).padStart(2,'0')}-${String(d.getDate()).padStart(2,'0')}`

/* ---------- Paint: draw and download a real PNG ---------- */
export function Paint({ctx}:any){const ref=useRef<any>(null);const drawing=useRef(false);const[color,setColor]=useState('#0f7bd7');const[size,setSize]=useState(4)
 useEffect(()=>{const c=ref.current;if(!c)return;const g=c.getContext('2d');g.fillStyle='#ffffff';g.fillRect(0,0,c.width,c.height)},[])
 const pos=(e:any)=>{const r=ref.current.getBoundingClientRect();return[(e.clientX-r.left)*ref.current.width/r.width,(e.clientY-r.top)*ref.current.height/r.height]}
 const move=(e:any)=>{if(!drawing.current)return;const g=ref.current.getContext('2d');const[x,y]=pos(e);g.strokeStyle=color;g.lineWidth=size;g.lineCap='round';g.lineTo(x,y);g.stroke()}
 const download=()=>{const a=document.createElement('a');a.href=ref.current.toDataURL('image/png');a.download='fenestra-painting.png';a.click();ctx.toast('Paint','PNG downloaded to this browser’s downloads')}
 return <div className="flex flex-col h-full min-h-0"><div className="flex items-center gap-2 px-3 py-2 flex-wrap" style={{borderBottom:'1px solid var(--line)'}}>
  {['#0f7bd7','#7c5cd6','#0e9f6e','#e05252','#e88a1d','#111111'].map(c=><button key={c} aria-label={'Brush color '+c} onClick={()=>setColor(c)} className="w-7 h-7 rounded-full border-2" style={{background:c,borderColor:color===c?'var(--text)':'transparent'}}/>)}
  <span className="flex items-center gap-1 text-sm">Size<input aria-label="Brush size" type="range" min={1} max={24} value={size} onChange={e=>setSize(+e.target.value)}/></span>
  <button className="btn2 text-sm" onClick={()=>{const c=ref.current;const g=c.getContext('2d');g.fillStyle='#fff';g.fillRect(0,0,c.width,c.height)}}>Clear</button>
  <button className="btn text-sm" onClick={download}>Download PNG</button></div>
  <div className="flex-1 p-3 min-h-0" style={{background:'var(--hover)'}}><canvas ref={ref} width={900} height={560} className="w-full h-full rounded-lg shadow touch-none cursor-crosshair" style={{background:'#fff'}}
   onPointerDown={e=>{drawing.current=true;const g=ref.current.getContext('2d');const[x,y]=pos(e);g.beginPath();g.moveTo(x,y);move(e)}}
   onPointerMove={move} onPointerUp={()=>drawing.current=false} onPointerLeave={()=>drawing.current=false}/></div></div>}
