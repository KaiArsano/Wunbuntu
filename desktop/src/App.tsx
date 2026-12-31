// Fenestra web desktop — the shell.
// The desktop starts directly on the workspace: there is no simulated boot or
// lock screen (the OS already booted and the user is already logged in), no
// invented apps, and no invented status. Everything shown comes from the
// system through FCL; every action is policy-checked by the user's broker.
import {useEffect,useRef,useState} from 'react'
import wallpaper from './assets/wallpaper.webp'
import {AIComp,TerminalComp,TaskMgr,Notepad,Explorer,SettingsComp,Calc,ClockApp,CalendarApp,Paint,Row,Tgl,Tier,gradient,setWallpaper} from './real'
import {Search,LayoutGrid,Sparkles,Terminal,Settings as SettingsIcon,Activity,FileText,Folder,Calculator as CalcIcon,Clock as ClockIcon,Paintbrush,Calendar as CalIcon,ChevronRight,ChevronLeft,ChevronDown,Plus,Power,RotateCcw,Moon,X,Minus,Square,Wifi,WifiOff,Battery,Shield,PanelLeft,PanelRight,Maximize2,Monitor,Palette,Bell,RefreshCw,LayoutList,Eraser,Sun} from 'lucide-react'
import {api,query} from './fenestra'

setWallpaper(wallpaper)

type AppId='files'|'terminal'|'ai'|'notepad'|'taskmgr'|'settings'|'calc'|'clock'|'calendar'|'paint'
const APPS:{id:AppId;label:string;icon:any;color:string;desc:string}[]=[
 {id:'files',label:'Files',icon:Folder,color:'#e8a33d',desc:'Browse your home folder'},
 {id:'terminal',label:'Terminal',icon:Terminal,color:'#26313d',desc:'Human shell and FCL console'},
 {id:'ai',label:'Fenestra AI',icon:Sparkles,color:'#7c5cd6',desc:'Goals → typed FCL plans → approved actions'},
 {id:'notepad',label:'Notepad',icon:FileText,color:'#4a90c4',desc:'Edit text files in your home folder'},
 {id:'taskmgr',label:'Task Manager',icon:Activity,color:'#2e9e62',desc:'Processes, memory and load'},
 {id:'settings',label:'Settings',icon:SettingsIcon,color:'#5b7a99',desc:'System state and desktop preferences'},
 {id:'calc',label:'Calculator',icon:CalcIcon,color:'#546e7a',desc:'Arithmetic'},
 {id:'clock',label:'Clock',icon:ClockIcon,color:'#37474f',desc:'World clock, stopwatch, timer'},
 {id:'calendar',label:'Calendar',icon:CalIcon,color:'#2471a3',desc:'Month view and notes'},
 {id:'paint',label:'Paint',icon:Paintbrush,color:'#e67e22',desc:'Sketch and download a PNG'}]
const appById=(id:string)=>APPS.find(a=>a.id===id)||APPS[0]
const PINNED:AppId[]=['files','terminal','ai','notepad','taskmgr','settings']
const DESKTOP_ICONS:AppId[]=['files','terminal','ai','notepad','taskmgr','settings']
const WIN_SIZE:any={settings:[920,600],files:[880,560],ai:[840,580],terminal:[800,500],taskmgr:[820,560],notepad:[760,520],calc:[360,520],clock:[720,480],calendar:[820,520],paint:[900,600]}
const BGS=[{id:'wallpaper',label:'Fenestra Bloom'},{id:'dusk',label:'Dusk'},{id:'meadow',label:'Meadow'},{id:'slate',label:'Slate'},{id:'sand',label:'Sand'}]
const ACCENTS=['#0f7bd7','#7c5cd6','#0e9f6e','#e05252','#e88a1d','#d64f9e','#1593a2','#546e7a']
const DEFAULT_PREFS={theme:'light',accent:ACCENTS[0],bg:'wallpaper',fontScale:100,taskAlign:'Center',reduceMotion:false,transparency:true}
type Prefs=typeof DEFAULT_PREFS
const loadPrefs=():Prefs=>{try{return{...DEFAULT_PREFS,...JSON.parse(localStorage.getItem('fenestra.prefs')||'{}')}}catch{return{...DEFAULT_PREFS}}}

function Logo({s=22}:{s?:number}){return <svg width={s} height={s} viewBox="0 0 24 24" aria-hidden="true"><rect x="2" y="3" width="9" height="8" rx="1.6" fill="var(--accent)"/><rect x="13" y="3" width="9" height="8" rx="1.6" fill="var(--accent)" opacity=".65"/><rect x="2" y="13" width="9" height="8" rx="1.6" fill="var(--accent)" opacity=".45"/><rect x="13" y="13" width="9" height="8" rx="1.6" fill="var(--accent)" opacity=".85"/></svg>}
function AppIcon({id,s=30}:{id:string,s?:number}){const a=appById(id);const I=a.icon;return <span className="inline-flex items-center justify-center rounded-[22%] shrink-0" style={{width:s,height:s,background:`linear-gradient(145deg,${a.color},${a.color}bb)`,color:'#fff',boxShadow:'0 3px 8px rgba(0,0,0,.25)'}}><I size={s*.58}/></span>}
function Seg({opts,val,set}:any){return <div className="flex flex-wrap gap-1 p-1 rounded-lg" style={{background:'var(--hover)'}}>{opts.map((o:string)=><button key={o} onClick={()=>set(o)} className="px-3 py-1.5 rounded-md text-sm font-medium" style={val===o?{background:'var(--surface)',boxShadow:'0 1px 4px rgba(0,0,0,.2)'}:{color:'var(--muted)'}}>{o}</button>)}</div>}
function Shell({children,className='',style,onKeyDown}:any){return <div className={`h-[100dvh] ${className}`} style={{boxSizing:'border-box',...style}} onKeyDown={onKeyDown}>{children}</div>}
function Fly({children,className='',style}:any){return <div className={`acrylic absolute bottom-3 z-[70] rounded-2xl pop ${className}`} style={style} onClick={e=>e.stopPropagation()}>{children}</div>}
function TaskBtn({label,onClick,children,running,active}:any){return <button aria-label={label} title={label} onClick={onClick} className="relative w-10 h-10 shrink-0 flex items-center justify-center rounded-lg hoverable transition-transform hover:-translate-y-0.5" style={active?{background:'var(--hover)'}:{}}>{children}{running&&<span className="absolute bottom-0.5 left-1/2 -translate-x-1/2 h-[3px] rounded-full" style={{width:active?16:6,background:active?'var(--accent)':'var(--muted)'}}/>}</button>}

export default function App(){
 const[prefs,setPrefsState]=useState<Prefs>(loadPrefs)
 const setPref=(k:string,v:any)=>setPrefsState(p=>{const n={...p,[k]:v};localStorage.setItem('fenestra.prefs',JSON.stringify(n));return n})
 useEffect(()=>{const r=document.documentElement;r.dataset.theme=prefs.theme;r.dataset.motion=prefs.reduceMotion?'reduce':'';r.dataset.transparency=prefs.transparency?'':'off'},[prefs])
 const[wins,setWins]=useState<any[]>([]);const[activeId,setActiveId]=useState<number|null>(null);const zRef=useRef(11);const idRef=useRef(1)
 const[flyout,setFlyout]=useState<string|null>(null);const[ctxMenu,setCtxMenu]=useState<any>(null);const[allApps,setAllApps]=useState(false);const[powerMenu,setPowerMenu]=useState(false)
 const[toasts,setToasts]=useState<any[]>([]);const[audit,setAudit]=useState<any[]>([])
 const[desks,setDesks]=useState([1]);const[desk,setDesk]=useState(1)
 const[settingsNav,setSettingsNav]=useState<any>({page:'home',key:0})
 const[iconSize,setIconSize]=useState(44);const[icons,setIcons]=useState<AppId[]>(DESKTOP_ICONS)
 const[now,setNow]=useState(new Date())
 const[status,setStatus]=useState<any>(null);const[me,setMe]=useState<any>(null);const[powerState,setPowerState]=useState<any>(null);const[netState,setNetState]=useState<any>(null);const[statusErr,setStatusErr]=useState('')
 const[powerPending,setPowerPending]=useState<string|null>(null)
 useEffect(()=>{const t=setInterval(()=>setNow(new Date()),10000);return()=>clearInterval(t)},[])
 // The broker's own status is read separately from FCL queries: when the AI
 // plane is stopped the queries are (correctly) denied, but the shell must
 // still learn the stopped state so it can offer "Resume".
 const refreshBroker=async()=>{try{const s=await api.proxy('status');setStatus(s);setStatusErr('')}catch(e:any){setStatusErr(e?.message||String(e))}}
 const refreshSystem=async()=>{const one=async(fcl:string,set:(v:any)=>void)=>{try{set(await query<any>(fcl))}catch{}}
  await Promise.all([one('user whoami',setMe),one('power status',setPowerState),one('network status',setNetState)])}
 const refreshStatus=async()=>{await Promise.all([refreshBroker(),refreshSystem()])}
 useEffect(()=>{refreshStatus();const t=setInterval(refreshStatus,20000);return()=>clearInterval(t)},[])
 // After a restart or shutdown request, wait for the server to answer again and reload.
 useEffect(()=>{if(!powerPending)return;const t=setInterval(async()=>{try{await api.health();clearInterval(t);location.reload()}catch{}},4000);return()=>clearInterval(t)},[powerPending])
 const timeStr=now.toLocaleTimeString([],{hour:'numeric',minute:'2-digit'});const dateStr=now.toLocaleDateString(undefined,{weekday:'long',month:'long',day:'numeric'})
 const toast=(title:string,msg:string)=>{const id=Date.now()+Math.random();setToasts(t=>[...t.slice(-19),{id,time:timeStr,title,msg}]);setTimeout(()=>setToasts(t=>t.filter(x=>x.id!==id)),5000)}
 const log=(what:string,outcome:string)=>setAudit(a=>[{time:timeStr,what,outcome},...a].slice(0,100))
 const focus=(id:number)=>{setActiveId(id);setWins(ws=>ws.map(w=>w.id===id?{...w,z:++zRef.current}:w))}
 const updateWin=(id:number,patch:any)=>setWins(ws=>ws.map(w=>w.id===id?{...w,...patch}:w))
 const closeWin=(id:number)=>setWins(ws=>ws.filter(w=>w.id!==id))
 const open=(app:AppId,seed?:any)=>{setFlyout(null);setCtxMenu(null);setPowerMenu(false)
  const ex=wins.find(w=>w.app===app&&w.desk===desk)
  if(ex){updateWin(ex.id,{min:false,seed});focus(ex.id);return}
  const[w,h]=WIN_SIZE[app]||[720,500];const n=wins.length%5
  const win={id:idRef.current++,app,x:Math.max(8,Math.min(window.innerWidth-w-16,120+n*36)),y:24+n*28,w:Math.min(w,window.innerWidth-16),h:Math.min(h,window.innerHeight-90),z:++zRef.current,min:false,max:window.innerWidth<640,snap:null,desk,seed}
  setWins(ws=>[...ws,win]);setActiveId(win.id)}
 const openSettings=(page:string)=>{setSettingsNav({page,key:Date.now()});open('settings',{page})}
 const openFile=(path:string)=>open('notepad',{path})
 const openFcl=(cmd:string)=>open('terminal',{tab:'FCL Console',cmd})
 const openAi=(tab:string)=>open('ai',{tab})
 const power=async(action:'suspend'|'reboot'|'shutdown')=>{setFlyout(null);setPowerMenu(false)
  // Show the in-progress state immediately: a reboot can stop the desktop
  // server before its response reaches the browser. If the broker refuses,
  // the overlay is replaced by the broker's own words.
  setPowerPending(action)
  let r:any
  try{r=await api.execute(`power ${action}`,true,false)}catch(e:any){r={ok:false,errors:e.message}}
  const res=r.execution?.results?.[0]
  log(`Power: ${action}`,res?.state==='completed'?'Requested':(res?.error||r.errors||'Denied'))
  if(res?.state==='completed')toast('Power',res.summary||`${action} requested`)
  else{setPowerPending(null);toast('Power',`${res?.error||r.errors||'The broker denied this action'}. Grant it with “fcl grant power:control” in the terminal if you want it allowed.`)}}
 const newFolder=async()=>{const name=window.prompt('New folder name','New folder');if(!name||!/^[\w .-]+$/.test(name)){if(name)toast('Desktop','Folder names may use letters, digits, spaces, dots and dashes only.');return}
  const r:any=await api.execute(`file mkdir ~/Desktop/${name}`,true,false).catch((e:any)=>({ok:false,errors:e.message}));const res=r.execution?.results?.[0]
  log(`New folder ${name}`,res?.state==='completed'?'Created':(res?.error||r.errors||'Denied'));toast('Desktop',res?.state==='completed'?res.summary:(res?.error||r.errors||'The broker denied this action'))}
 const ctx:any={open,openSettings,openFile,openFcl,openAi,toast,log,prefs,setPref,power,timeStr,dateStr,focus,updateWin,closeWin,activeId,audit,settingsNav,status,me,refreshStatus,refreshBroker}
 const toggleFly=(name:string)=>{setFlyout(flyout===name?null:name);setCtxMenu(null);setPowerMenu(false)}
 const visibleWins=wins.filter(w=>w.desk===desk&&!w.min)
 const runningApps=Array.from(new Set(wins.filter(w=>w.desk===desk).map(w=>w.app)))
 const bgCss=prefs.bg==='wallpaper'?`url(${wallpaper}) center/cover`:gradient(prefs.bg)
 const shellStyle:any={'--accent':prefs.accent,fontSize:prefs.fontScale+'%'}
 const stopped=!!status?.stopped
 return <Shell className="flex flex-col overflow-x-clip" style={{...shellStyle,background:'var(--bg)',color:'var(--text)'}} onKeyDown={e=>{if(e.key==='Escape'){setFlyout(null);setCtxMenu(null);setPowerMenu(false)}}}>
  <h1 className="sr-only">Fenestra desktop</h1>
  <main className="relative flex-1 min-h-0 overflow-hidden" style={{background:bgCss}} onClick={()=>{setFlyout(null);setCtxMenu(null)}} onContextMenu={e=>{e.preventDefault();setCtxMenu({x:Math.min(e.clientX,window.innerWidth-230),y:Math.min(e.clientY,window.innerHeight-420)})}}>
   <div className="absolute top-2 left-2 bottom-2 flex flex-col flex-wrap gap-1 content-start max-w-[76vw]">
    {icons.map(id=><button key={id} onClick={e=>{e.stopPropagation();open(id)}} title={appById(id).desc} className="flex flex-col items-center gap-1 w-[76px] py-2 rounded-lg hover:bg-white/15 focus:bg-white/20" aria-label={'Open '+appById(id).label}>
     <AppIcon id={id} s={iconSize}/><span className="text-[11px] leading-tight text-white text-center px-0.5" style={{textShadow:'0 1px 4px rgba(0,0,0,.75)'}}>{appById(id).label}</span></button>)}
   </div>
   {visibleWins.map(w=><WinShell key={w.id} win={w} ctx={ctx}><Content app={w.app} seed={w.seed} ctx={ctx}/></WinShell>)}
   {ctxMenu&&<DesktopMenu x={ctxMenu.x} y={ctxMenu.y} ctx={ctx} iconSize={iconSize} setIconSize={setIconSize} sort={()=>setIcons([...icons].sort((a,b)=>appById(a).label.localeCompare(appById(b).label)))} newFolder={newFolder} close={()=>setCtxMenu(null)}/>}
   {flyout==='start'&&<StartMenu ctx={ctx} allApps={allApps} setAllApps={setAllApps} power={power} powerMenu={powerMenu} setPowerMenu={setPowerMenu}/>}
   {flyout==='search'&&<SearchFly ctx={ctx}/>}
   {flyout==='quick'&&<QuickSettings ctx={ctx} powerState={powerState} netState={netState} statusErr={statusErr}/>}
   {flyout==='notif'&&<NotifFly toasts={toasts} clear={()=>setToasts([])} close={()=>setFlyout(null)}/>}
   {flyout==='taskview'&&<TaskView ctx={ctx} wins={wins} desks={desks} desk={desk} setDesk={setDesk} addDesk={()=>{const d=Math.max(...desks)+1;setDesks([...desks,d]);setDesk(d)}} pick={(w:any)=>{setDesk(w.desk);updateWin(w.id,{min:false});focus(w.id);setFlyout(null)}}/>}
   {toasts.length>0&&<div className="absolute bottom-3 right-3 z-[90] flex flex-col gap-2 w-[min(340px,92vw)]" aria-live="polite">
    {toasts.slice(-3).map(t=><div key={t.id} className="acrylic rounded-xl p-3.5 slidein flex gap-3" role="status"><Bell size={18} className="shrink-0 mt-0.5" style={{color:'var(--accent)'}}/><div className="flex-1 min-w-0"><div className="font-semibold text-sm">{t.title}</div><div className="text-sm [overflow-wrap:anywhere]" style={{color:'var(--muted)'}}>{t.msg}</div></div><button aria-label="Dismiss notification" className="p-1 rounded hoverable self-start" onClick={()=>setToasts(toasts.filter(x=>x.id!==t.id))}><X size={14}/></button></div>)}</div>}
  </main>
  <footer className="relative h-12 shrink-0 flex items-center px-2 gap-1 acrylic !border-x-0 !border-b-0" style={{borderRadius:0,boxShadow:'none'}}>
   <div className={`flex items-center gap-1 ${prefs.taskAlign==='Center'?'absolute left-1/2 -translate-x-1/2':''} max-w-[calc(100vw-190px)] overflow-x-auto scrollthin`}>
    <TaskBtn label="Start" active={flyout==='start'} onClick={()=>toggleFly('start')}><Logo s={22}/></TaskBtn>
    <TaskBtn label="Search" active={flyout==='search'} onClick={()=>toggleFly('search')}><Search size={20} style={{color:'var(--accent)'}}/></TaskBtn>
    <TaskBtn label="Task View" active={flyout==='taskview'} onClick={()=>toggleFly('taskview')}><LayoutGrid size={20}/></TaskBtn>
    <span className="w-px h-6 mx-0.5 shrink-0" style={{background:'var(--line)'}}/>
    {['files','settings','ai','terminal'].map(id=><TaskBtn key={id} label={appById(id).label} running={runningApps.includes(id)} active={wins.some(w=>w.app===id&&w.id===activeId&&!w.min)} onClick={()=>open(id as AppId)}><AppIcon id={id} s={26}/></TaskBtn>)}
    {runningApps.filter(id=>!['files','settings','ai','terminal'].includes(id)).map(id=><TaskBtn key={id} label={appById(id).label} running active={wins.some(w=>w.app===id&&w.id===activeId&&!w.min)} onClick={()=>open(id as AppId)}><AppIcon id={id} s={26}/></TaskBtn>)}
   </div>
   <div className="flex-1"/>
   {stopped&&<button aria-label="AI control is stopped" title="AI control is stopped — no FCL command will run" className="p-1.5 rounded hoverable" style={{color:'#e88a1d'}} onClick={()=>openAi('Permissions')}><Shield size={16}/></button>}
   <span className="hidden sm:flex items-center gap-1 text-xs px-1" style={{color:'var(--muted)'}} title={status?.helper_available?'Privileged helper installed':'Privileged helper not available'}><Power size={15}/>{powerState?.on_battery&&<><Battery size={16}/>battery</>}</span>
   <button aria-label="System tray" className="p-1.5 rounded hoverable hidden sm:block" onClick={()=>toggleFly('quick')}><ChevronDown size={15} className="rotate-180"/></button>
   <button aria-label="Quick settings" onClick={()=>toggleFly('quick')} className="flex items-center gap-2 px-2.5 py-1.5 rounded-lg hoverable" style={flyout==='quick'?{background:'var(--hover)'}:{}}>
    {netState?(netState.manager==='NetworkManager'?<Wifi size={16}/>:<WifiOff size={16}/>):<WifiOff size={16} style={{color:'var(--muted)'}}/>}
    {status?.helper_available?<Power size={15} style={{color:'var(--muted)'}}/>:<Power size={15} style={{color:'var(--muted)'}}/>}
    <span className="hidden sm:flex items-center gap-1 text-xs">{me?.name||'…'}</span></button>
   <button aria-label="Notifications and calendar" onClick={()=>toggleFly('notif')} className="relative px-2.5 py-1 rounded-lg hoverable text-right leading-tight" style={flyout==='notif'?{background:'var(--hover)'}:{}}>
    <span className="block text-xs font-medium">{timeStr}</span><span className="hidden sm:block text-[11px]" style={{color:'var(--muted)'}}>{now.toLocaleDateString()}</span>
    {toasts.length>0&&<span className="absolute -top-0.5 -right-0.5 min-w-[16px] h-4 px-0.5 rounded-full text-[10px] text-white flex items-center justify-center" style={{background:'var(--accent)'}}>{toasts.length}</span>}</button>
   <button aria-label="Show desktop" className="w-2 self-stretch rounded hoverable shrink-0" style={{borderLeft:'1px solid var(--line)'}} onClick={()=>{const anyVisible=wins.some(w=>!w.min&&w.desk===desk);setWins(ws=>ws.map(w=>w.desk===desk?{...w,min:anyVisible}:w))}}/>
  </footer>
  {powerPending&&<div role="alertdialog" aria-label="Power action in progress" className="absolute inset-0 z-[100] flex items-center justify-center fadein" style={{background:'rgba(8,14,22,.75)',backdropFilter:'blur(10px)'}}><div className="text-center text-white max-w-md px-6">
   <Logo s={56}/><div className="text-xl mt-4 font-light">{powerPending==='reboot'?'Restart requested':powerPending==='shutdown'?'Shut down requested':'Suspend requested'}</div>
   <div className="text-sm text-white/70 mt-2">{powerPending==='shutdown'?'The system is shutting down. Start it again and reload this page when it is back.':'Waiting for the system to come back. This page reloads automatically.'}</div>
   <button className="btn2 mt-5" onClick={()=>location.reload()}>Reload now</button></div></div>}
 </Shell>}

function Content({app,seed,ctx}:any){switch(app){
 case 'files':return <Explorer ctx={ctx} pathSeed={seed?.path}/>
 case 'terminal':return <TerminalComp ctx={ctx} initialTab={seed?.tab} seed={seed?.cmd}/>
 case 'ai':return <AIComp ctx={ctx} initialTab={seed?.tab}/>
 case 'notepad':return <Notepad ctx={ctx} seedPath={seed?.path}/>
 case 'taskmgr':return <TaskMgr ctx={ctx}/>
 case 'settings':return <SettingsComp ctx={ctx}/>
 case 'calc':return <Calc/>
 case 'clock':return <ClockApp ctx={ctx}/>
 case 'calendar':return <CalendarApp/>
 case 'paint':return <Paint ctx={ctx}/>
 default:return <div className="p-6 text-sm">This app is not available.</div>}}

/* ---------- Window shell ---------- */
function WinShell({win,ctx,children}:any){
 const drag=(e:any,mode:string)=>{if(win.max&&mode==='move')return;e.preventDefault();ctx.focus(win.id)
  const sx=e.clientX,sy=e.clientY,o={...win}
  const mv=(ev:any)=>{const dx=ev.clientX-sx,dy=ev.clientY-sy
   if(mode==='move')ctx.updateWin(win.id,{x:Math.max(-o.w+120,o.x+dx),y:Math.max(0,o.y+dy),snap:null})
   else ctx.updateWin(win.id,{w:Math.max(320,o.w+dx),h:Math.max(240,o.h+dy),snap:null})}
  const up=()=>{window.removeEventListener('pointermove',mv);window.removeEventListener('pointerup',up)}
  window.addEventListener('pointermove',mv);window.addEventListener('pointerup',up)}
 const a=appById(win.app);const active=ctx.activeId===win.id
 const style:any=win.max?{left:0,top:0,width:'100%',height:'100%',zIndex:win.z,borderRadius:0}
  :win.snap==='left'?{left:0,top:0,width:'50%',height:'100%',zIndex:win.z}
  :win.snap==='right'?{left:'50%',top:0,width:'50%',height:'100%',zIndex:win.z}
  :{left:win.x,top:win.y,width:win.w,height:win.h,zIndex:win.z}
 return <section aria-label={a.label+' window'} className="fen-win acrylic absolute flex flex-col overflow-hidden pop" style={{...style,borderRadius:win.max?0:12,opacity:active?1:.97}} onPointerDown={()=>ctx.focus(win.id)}>
  <div className="flex items-center gap-2 pl-3 pr-1 h-10 shrink-0 select-none group" onPointerDown={e=>drag(e,'move')} onDoubleClick={()=>ctx.updateWin(win.id,{max:!win.max})}>
   <AppIcon id={win.app} s={18}/><span className="text-[13px] font-medium truncate flex-1">{a.label}</span>
   <span className="hidden sm:flex items-center opacity-0 group-hover:opacity-100 transition-opacity" onPointerDown={e=>e.stopPropagation()}>
    <button aria-label="Snap left" className="p-1.5 rounded hoverable" onClick={()=>ctx.updateWin(win.id,{snap:'left',max:false})}><PanelLeft size={14}/></button>
    <button aria-label="Snap right" className="p-1.5 rounded hoverable" onClick={()=>ctx.updateWin(win.id,{snap:'right',max:false})}><PanelRight size={14}/></button>
    <button aria-label="Snap maximize" className="p-1.5 rounded hoverable" onClick={()=>ctx.updateWin(win.id,{max:true,snap:null})}><Maximize2 size={13}/></button></span>
   <span className="flex items-center" onPointerDown={e=>e.stopPropagation()}>
    <button aria-label={'Minimize '+a.label} className="w-11 h-8 flex items-center justify-center rounded hoverable" onClick={()=>ctx.updateWin(win.id,{min:true})}><Minus size={15}/></button>
    <button aria-label={(win.max?'Restore ':'Maximize ')+a.label} className="w-11 h-8 flex items-center justify-center rounded hoverable" onClick={()=>ctx.updateWin(win.id,{max:!win.max,snap:null})}><Square size={win.max?12:13}/></button>
    <button aria-label={'Close '+a.label} className="w-11 h-8 flex items-center justify-center rounded hover:bg-red-500 hover:text-white" onClick={()=>ctx.closeWin(win.id)}><X size={16}/></button></span>
  </div>
  <div className="flex-1 min-h-0" style={{background:'var(--surface2)'}}>{children}</div>
  {!win.max&&<div aria-hidden="true" className="absolute bottom-0 right-0 w-5 h-5 cursor-nwse-resize" onPointerDown={e=>drag(e,'resize')}/>}
 </section>}

/* ---------- Desktop context menu ---------- */
function DesktopMenu({x,y,ctx,iconSize,setIconSize,sort,newFolder,close}:any){
 const[view,setView]=useState(false)
 const item=(label:string,fn:()=>void,icon?:any)=>{const I=icon;return <button key={label} className="w-full flex items-center gap-2.5 px-3 py-1.5 rounded-md text-sm hoverable text-left" onClick={fn}>{I?<I size={15}/>:<span className="w-[15px]"/>}{label}</button>}
 return <div className="acrylic absolute z-[75] rounded-xl p-1.5 w-[218px] pop" style={{left:x,top:y}} onClick={e=>e.stopPropagation()} role="menu" aria-label="Desktop menu">
  <button className="w-full flex items-center gap-2.5 px-3 py-1.5 rounded-md text-sm hoverable text-left" onClick={()=>setView(!view)}><LayoutList size={15}/>View<ChevronRight size={14} className="ml-auto"/></button>
  {view&&<div className="ml-4 mb-1" style={{borderLeft:'1px solid var(--line)'}}>{item('Large icons',()=>{setIconSize(56);close()})}{item('Medium icons',()=>{setIconSize(44);close()})}{item('Small icons',()=>{setIconSize(32);close()})}</div>}
  {item('Sort by name',()=>{sort();close()})}
  <div className="my-1" style={{borderTop:'1px solid var(--line)'}}/>
  {item('New folder',()=>{newFolder();close()},Plus)}
  {item('Open in Terminal',()=>{ctx.open('terminal');close()},Terminal)}
  {item('Ask Fenestra AI',()=>{ctx.open('ai');close()},Sparkles)}
  <div className="my-1" style={{borderTop:'1px solid var(--line)'}}/>
  {item('Display settings',()=>{ctx.openSettings('display');close()},Monitor)}
  {item('Personalize',()=>{ctx.openSettings('appearance');close()},Palette)}
 </div>}

/* ---------- Start ---------- */
function StartMenu({ctx,allApps,setAllApps,power,powerMenu,setPowerMenu}:any){
 const tile=(id:AppId)=><button key={id} onClick={()=>ctx.open(id)} className="flex flex-col items-center gap-1.5 py-3 rounded-lg hoverable" aria-label={'Open '+appById(id).label} title={appById(id).desc}>
  <AppIcon id={id} s={34}/><span className="text-[11px] leading-tight text-center px-0.5">{appById(id).label}</span></button>
 const me=ctx.me
 return <Fly className="left-1/2 -translate-x-1/2 w-[min(600px,94vw)] max-h-[calc(100%-24px)] flex flex-col overflow-hidden">
  <div className="overflow-y-auto scrollthin p-5 sm:p-7">
   {!allApps?<>
    <div className="flex items-center justify-between mb-2"><span className="font-semibold text-sm">Pinned</span><button className="btn2 !py-1 text-xs flex items-center gap-1" onClick={()=>setAllApps(true)}>All apps<ChevronRight size={13}/></button></div>
    <div className="grid grid-cols-3 sm:grid-cols-6">{PINNED.map(tile)}</div>
    <div className="text-xs mt-5" style={{color:'var(--muted)'}}>{ctx.status?`${ctx.status.catalogue_version?'Catalogue v'+ctx.status.catalogue_version+' · ':''}${ctx.status.adapters?.length||0} adapters · ${ctx.status.pending_approvals||0} approval(s) pending`:ctx.statusErr?'The control plane is not reachable. Check that fenestra-broker is running.':'Reading system status…'}</div>
   </>:<><div className="flex items-center justify-between mb-2"><span className="font-semibold text-sm">All apps</span><button className="btn2 !py-1 text-xs flex items-center gap-1" onClick={()=>setAllApps(false)}><ChevronLeft size={13}/>Back</button></div>
    <div className="space-y-0.5">{[...APPS].sort((a,b)=>a.label.localeCompare(b.label)).map(a=><button key={a.id} onClick={()=>ctx.open(a.id)} className="w-full flex items-center gap-3 px-2 py-1.5 rounded-lg hoverable text-left text-sm"><AppIcon id={a.id} s={26}/><span className="flex-1">{a.label}</span><span className="text-xs" style={{color:'var(--muted)'}}>{a.desc}</span></button>)}</div></>}
  </div>
  <div className="relative flex items-center px-5 sm:px-7 py-3" style={{borderTop:'1px solid var(--line)',background:'var(--hover)'}}>
   <button className="flex items-center gap-2.5 px-2 py-1.5 rounded-lg hoverable" onClick={()=>ctx.openSettings('about')}>
    <span className="w-8 h-8 rounded-full flex items-center justify-center text-white font-semibold text-sm" style={{background:'var(--accent)'}}>{(me?.name||'?').slice(0,1).toUpperCase()}</span>
    <span className="text-sm font-medium">{me?.name||'Unknown user'}</span></button>
   <span className="flex-1"/>
   <button aria-label="Power" aria-expanded={powerMenu} className="p-2.5 rounded-lg hoverable" onClick={()=>setPowerMenu(!powerMenu)}><Power size={18}/></button>
   {powerMenu&&<div className="acrylic absolute right-4 bottom-14 rounded-xl p-1.5 w-48 pop z-10" role="menu" aria-label="Power menu">
    {[['suspend','Suspend',Moon],['reboot','Restart',RotateCcw],['shutdown','Shut down',Power]].map(([id,n,I]:any)=>
     <button key={id} role="menuitem" onClick={()=>power(id)} className="w-full flex items-center gap-2.5 px-3 py-2 rounded-md text-sm hoverable text-left"><I size={15}/>{n}</button>)}</div>}
  </div></Fly>}

/* ---------- Search: apps and the real command catalogue ---------- */
function SearchFly({ctx}:any){
 const[q,setQ]=useState('');const[cat,setCat]=useState<any[]>([]);const[err,setErr]=useState('')
 useEffect(()=>{api.catalogue().then(c=>setCat(c.commands||c.catalogue||[])).catch(e=>setErr(e.message))},[])
 const ql=q.trim().toLowerCase()
 const apps=APPS.filter(a=>(a.label+' '+a.desc).toLowerCase().includes(ql))
 const cmds=ql?cat.filter((c:any)=>(`${c.domain} ${c.verb} ${c.summary}`).toLowerCase().includes(ql)).slice(0,8):[]
 const head=(t:string)=><div className="text-xs font-semibold uppercase tracking-wide mt-4 mb-1.5" style={{color:'var(--muted)'}}>{t}</div>
 return <Fly className="left-1/2 -translate-x-1/2 w-[min(620px,94vw)] max-h-[calc(100%-24px)] flex flex-col overflow-hidden">
  <div className="p-4 pb-0"><div className="relative"><Search size={17} className="absolute left-3 top-3" style={{color:'var(--muted)'}}/>
   <input autoFocus aria-label="Search Fenestra" value={q} onChange={e=>setQ(e.target.value)} placeholder="Search apps and FCL commands" className="field !pl-9 !py-2.5"/></div></div>
  <div className="overflow-y-auto scrollthin px-4 pb-4">
   {ql&&apps.length>0&&<>{head('Apps')}<div className="grid grid-cols-4 sm:grid-cols-6">{apps.map(a=><button key={a.id} onClick={()=>ctx.open(a.id)} className="flex flex-col items-center gap-1.5 py-2.5 rounded-lg hoverable"><AppIcon id={a.id} s={32}/><span className="text-[11px] text-center leading-tight px-0.5">{a.label}</span></button>)}</div></>}
   {ql&&cmds.length>0&&<>{head('FCL commands')}{cmds.map((c:any)=><button key={c.id} onClick={()=>ctx.openFcl(`${c.domain} ${c.verb}`)} className="w-full flex items-center gap-3 px-2 py-1.5 rounded-lg hoverable text-left text-sm"><Tier r={c.risk}/><span className="flex-1 min-w-0"><span className="font-mono text-xs">{c.domain} {c.verb}</span>{c.args?.length>0&&<span className="font-mono text-xs" style={{color:'var(--muted)'}}> {' '+c.args.map((a:any)=>a.optional?`[${a.name}]`:`<${a.name}>`).join(' ')}</span>}<span className="block text-xs" style={{color:'var(--muted)'}}>{c.summary}</span></span><ChevronRight size={14} style={{color:'var(--muted)'}}/></button>)}</>}
   {err&&<p className="text-xs mt-3" style={{color:'#e05252'}}>Command catalogue unavailable: {err}</p>}
   {!ql&&<p className="text-sm mt-4" style={{color:'var(--muted)'}}>Type to search the {cat.length||''} typed FCL commands this system accepts, or the desktop's apps.</p>}
   {ql&&!apps.length&&!cmds.length&&!err&&<p className="text-sm mt-4" style={{color:'var(--muted)'}}>No results for “{q}”.</p>}
  </div></Fly>}

/* ---------- Quick settings: real state, real controls ---------- */
function QuickSettings({ctx,powerState,netState,statusErr}:any){
 const p=ctx.prefs;const[night,setNight]=useState(localStorage.getItem('fenestra.night')==='1')
 useEffect(()=>{document.documentElement.dataset.night=night?'1':'';localStorage.setItem('fenestra.night',night?'1':'0')},[night])
 const status=ctx.status
 const Tile=({label,on,onClick,icon,disabled}:any)=>{const I=icon;return <button aria-pressed={!!on} aria-label={label} disabled={disabled} onClick={onClick} className="rounded-xl p-3 flex flex-col items-start gap-2 text-left hoverable" style={{background:on?'var(--accent)':'var(--card)',color:on?'#fff':'var(--text)',border:'1px solid var(--line)'}}><I size={18}/><span className="text-xs font-medium leading-tight">{label}</span></button>}
 return <Fly className="right-3 w-[min(380px,94vw)] overflow-y-auto scrollthin p-4">
  <div className="grid grid-cols-3 gap-2">
   <Tile label={p.theme==='dark'?'Dark mode':'Light mode'} on={p.theme==='dark'} onClick={()=>ctx.setPref('theme',p.theme==='dark'?'light':'dark')} icon={p.theme==='dark'?Moon:Sun}/>
   <Tile label="Night light" on={night} onClick={()=>setNight(!night)} icon={Moon}/>
   <Tile label="Reduce motion" on={p.reduceMotion} onClick={()=>ctx.setPref('reduceMotion',!p.reduceMotion)} icon={Eraser}/>
  </div>
  <div className="mt-3 space-y-1">
   <Row title="AI control" desc={status?(status.stopped?'Stopped — no FCL command runs':'Running — scoped and revocable'):(statusErr?'Control plane unreachable':'Reading…')} right={<button className={status?.stopped?'btn':'btn2'} disabled={!status} onClick={async()=>{await api.proxy(status.stopped?'resume':'stop');ctx.log(status.stopped?'AI control resumed':'AI control stopped','Done');await ctx.refreshBroker();ctx.refreshStatus()}}>{status?.stopped?'Resume':'Stop'}</button>}/>
   {status&&status.pending_approvals>0&&<Row title={`${status.pending_approvals} approval(s) pending`} desc="Approve or reject them in Fenestra AI" onClick={()=>ctx.openAi('Plan')}/>}
   <Row title="Network" desc={netState?(netState.manager==='NetworkManager'?'Managed by NetworkManager':'NetworkManager not reachable from the broker'):(status?.stopped?'Not readable while AI control is stopped':'Reading…')} onClick={()=>ctx.openSettings('network')}/>
   <Row title="Power" desc={powerState?(powerState.on_battery?'On battery':'On mains power'):(status?.stopped?'Not readable while AI control is stopped':'Reading…')} onClick={()=>ctx.openSettings('power')}/>
   {ctx.me&&<Row title={ctx.me.name} desc={`Home ${ctx.me.home}`} onClick={()=>ctx.openSettings('about')}/>}
  </div></Fly>}

function NotifFly({toasts,clear,close}:any){return <Fly className="right-3 w-[min(380px,94vw)] max-h-[70vh] flex flex-col overflow-hidden">
 <div className="flex items-center px-4 pt-3 pb-2"><span className="font-semibold text-sm flex-1">Notifications</span><button className="btn2 !py-1 text-xs" onClick={clear} disabled={!toasts.length}>Clear all</button><button aria-label="Close notifications" className="p-1.5 ml-1 rounded hoverable" onClick={close}><X size={14}/></button></div>
 <div className="overflow-y-auto scrollthin px-3 pb-3 space-y-1.5">{toasts.length?toasts.map(t=><div key={t.id} className="card p-3 text-sm"><div className="flex gap-2"><Bell size={15} className="shrink-0 mt-0.5" style={{color:'var(--accent)'}}/><div className="min-w-0"><div className="font-medium">{t.title}</div><div className="text-xs [overflow-wrap:anywhere]" style={{color:'var(--muted)'}}>{t.msg}</div></div><span className="text-[11px] shrink-0" style={{color:'var(--muted)'}}>{t.time}</span></div></div>):<p className="text-sm p-2" style={{color:'var(--muted)'}}>No notifications in this session. Actions you approve are reported here.</p>}</div></Fly>}

function TaskView({ctx,wins,desks,desk,setDesk,addDesk,pick}:any){
 return <div className="absolute inset-0 z-[65] fadein flex flex-col" style={{background:'rgba(10,18,28,.45)',backdropFilter:'blur(16px)'}} onClick={e=>e.stopPropagation()}>
  <div className="flex-1 overflow-y-auto scrollthin p-5">
   {wins.length?<div className="grid grid-cols-2 lg:grid-cols-3 gap-4 max-w-4xl mx-auto">{wins.map((w:any)=>
    <button key={w.id} onClick={()=>pick(w)} className="rounded-xl overflow-hidden text-left shadow-2xl hover:scale-[1.02] transition-transform" style={{background:'var(--surface)'}} aria-label={'Switch to '+appById(w.app).label}>
     <span className="flex items-center gap-2 px-3 py-2 text-sm font-medium"><AppIcon id={w.app} s={18}/>{appById(w.app).label}<span className="ml-auto text-xs" style={{color:'var(--muted)'}}>Desktop {w.desk}{w.min?' · minimized':''}</span></span>
     <span className="block h-28 sm:h-36" style={{background:ctx.prefs.bg==='wallpaper'?`url(${wallpaper}) center/cover`:gradient(ctx.prefs.bg)}}><span className="flex h-full items-center justify-center"><AppIcon id={w.app} s={52}/></span></span></button>)}</div>
   :<p className="text-center text-white mt-16">No open windows. Open an app from Start.</p>}
  </div>
  <div className="flex items-center justify-center gap-3 pb-5 px-4 flex-wrap">
   {desks.map((d:number)=><button key={d} onClick={()=>setDesk(d)} aria-label={'Switch to desktop '+d} className="rounded-xl overflow-hidden border-2 w-36" style={{borderColor:d===desk?'#fff':'transparent'}}><span className="block h-16" style={{background:ctx.prefs.bg==='wallpaper'?`url(${wallpaper}) center/cover`:gradient(ctx.prefs.bg)}}/><span className="block text-white text-xs py-1.5" style={{background:'rgba(0,0,0,.45)'}}>Desktop {d}{d===desk?' · current':''}</span></button>)}
   <button onClick={addDesk} className="w-36 h-[92px] rounded-xl border-2 border-dashed border-white/50 text-white flex flex-col items-center justify-center gap-1 hover:bg-white/10" aria-label="New desktop"><Plus size={22}/><span className="text-xs">New desktop</span></button>
  </div></div>}
