import ctypes as c,struct,os,json
from game_process import identity_from_handle, identity_matches
from ctypes import wintypes as w
k=c.WinDLL('kernel32',use_last_error=True);n=c.WinDLL('ntdll')
k.OpenProcess.argtypes=[w.DWORD,w.BOOL,w.DWORD];k.OpenProcess.restype=w.HANDLE
k.GetCurrentProcess.restype=w.HANDLE;k.CloseHandle.argtypes=[w.HANDLE]
k.PssCaptureSnapshot.argtypes=[w.HANDLE,w.DWORD,w.DWORD,c.POINTER(w.HANDLE)];k.PssCaptureSnapshot.restype=w.DWORD
k.PssQuerySnapshot.argtypes=[w.HANDLE,c.c_int,c.c_void_p,w.DWORD];k.PssQuerySnapshot.restype=w.DWORD
k.PssFreeSnapshot.argtypes=[w.HANDLE,w.HANDLE];k.PssFreeSnapshot.restype=w.DWORD
k.ReadProcessMemory.argtypes=[w.HANDLE,c.c_void_p,c.c_void_p,c.c_size_t,c.POINTER(c.c_size_t)];k.ReadProcessMemory.restype=w.BOOL
k.K32EnumProcessModulesEx.argtypes=[w.HANDLE,c.POINTER(w.HMODULE),w.DWORD,c.POINTER(w.DWORD),w.DWORD];k.K32EnumProcessModulesEx.restype=w.BOOL
k.K32GetModuleFileNameExW.argtypes=[w.HANDLE,w.HMODULE,w.LPWSTR,w.DWORD];k.K32GetModuleFileNameExW.restype=w.DWORD
class MBI(c.Structure):
 _fields_=[('BaseAddress',c.c_void_p),('AllocationBase',c.c_void_p),('AllocationProtect',w.DWORD),('PartitionId',w.WORD),('RegionSize',c.c_size_t),('State',w.DWORD),('Protect',w.DWORD),('Type',w.DWORD)]
k.VirtualQueryEx.argtypes=[w.HANDLE,c.c_void_p,c.POINTER(MBI),c.c_size_t];k.VirtualQueryEx.restype=c.c_size_t
POLICY_PATH=os.path.join(os.path.dirname(os.path.abspath(__file__)),'sampling-policy.json')
LAST_PHASE='init'
LAST_RELEASE_ERROR=None
def set_phase(phase):
 global LAST_PHASE
 LAST_PHASE=phase
def _pss_error(code,label):
 try:
  e=OSError(int(code),label);e.winerror=int(code);return e
 except Exception:
  return OSError(int(code),label)
def _record_release_error(code):
 global LAST_RELEASE_ERROR
 LAST_RELEASE_ERROR={'code':int(code),'phase':LAST_PHASE}
 try:
  import capture_diagnostics as diag
  now=diag.memory_snapshot(include_game=True, include_processes=True)
  now.update({
   'event':'pss_release_error','stage':'pss_release','error_kind':'pss_release_error',
   'error_code':int(code),'error_category':'pss_release',
   'error':f'PssFreeSnapshot failed with WinError {int(code)}',
   'worker_pid':os.getpid(),'snapshot_phase':LAST_PHASE,
  })
  diag.append_jsonl(os.path.join(os.path.dirname(os.path.abspath(__file__)),'state','capture-failures.jsonl'),now)
 except Exception:
  pass
class SnapshotDisabledError(RuntimeError):pass
def require_pss_enabled():
 try:
  with open(POLICY_PATH,encoding='utf8') as f:policy=json.load(f)
 except (OSError,ValueError):policy={}
 if policy.get('pss_capture_enabled') is not True:
  raise SnapshotDisabledError('PSS capture is disabled because it causes game hitches. No process was opened or suspended. Use a verified non-suspending reader; do not automatically fall back to PSS.')
class Snapshot:
 def __init__(self,pid=None,manual_once=False,identity=None):
  # A manual capture may supply the current PID after a game restart; there is
  # no baked-in PID default (the server discovers it from the running game).
  self.pid=int(os.environ.get('PETITPLANET_PID', pid if pid is not None else 0));self.target=None;self.snap=w.HANDLE();self.handle=w.HANDLE();self._manual_once=manual_once
  self.expected_identity=identity
  self.identity=None
 def __enter__(self):
  if not self._manual_once:require_pss_enabled()
  self._manual_once=False
  set_phase('open_target')
  self.target=k.OpenProcess(0x1480,False,self.pid)
  if not self.target:raise c.WinError(c.get_last_error())
  # Re-read identity from the actually opened process handle. If Windows
  # recycled the PID between discovery and OpenProcess, abort before taking a
  # snapshot instead of attaching to an unrelated process.
  set_phase('identity_check')
  self.identity=identity_from_handle(self.target)
  if self.expected_identity and not identity_matches(self.identity,self.expected_identity):
   k.CloseHandle(self.target);self.target=None
   raise RuntimeError('PetitPlanet process identity changed before capture; refusing to attach')
  set_phase('pss_create')
  error=k.PssCaptureSnapshot(self.target,1,0,c.byref(self.snap))
  if error:self.__exit__(None,None,None);raise _pss_error(error,'PssCaptureSnapshot')
  set_phase('pss_query')
  error=k.PssQuerySnapshot(self.snap,1,c.byref(self.handle),c.sizeof(self.handle))
  if error:self.__exit__(None,None,None);raise _pss_error(error,'PssQuerySnapshot')
  set_phase('pss_ready')
  return self
 def __exit__(self,*args):
  # PssQuerySnapshot returns a handle to the VA-clone snapshot process. It
  # must be closed explicitly; otherwise each capture leaves an empty
  # PetitPlanet.exe clone behind (0 threads, large private commit), eventually
  # causing PSS 1450/1455 commitment-limit failures.
  global LAST_RELEASE_ERROR
  set_phase('pss_release')
  if self.handle and self.handle.value:
   k.CloseHandle(self.handle)
   self.handle=w.HANDLE()
  if self.snap.value:
   err=k.PssFreeSnapshot(k.GetCurrentProcess(),self.snap)
   if err:
    set_phase('pss_release_failed')
    print('Snapshot free error',err,flush=True)
    _record_release_error(err)
   else:
    set_phase('pss_released')
   self.snap=w.HANDLE()
  if self.target:k.CloseHandle(self.target);self.target=None
 def read(self,address,size):
  b=c.create_string_buffer(size);nread=c.c_size_t()
  ok=k.ReadProcessMemory(self.handle,c.c_void_p(int(address)),b,size,c.byref(nread))
  if nread.value!=size:raise OSError(c.get_last_error(),f'Read {address:x} size {size}, got {nread.value}')
  return b.raw
 def u64(self,address):return struct.unpack('<Q',self.read(address,8))[0]
 def u32(self,address):return struct.unpack('<I',self.read(address,4))[0]
 def modules(self):
  mods=(w.HMODULE*2048)();needed=w.DWORD()
  if not k.K32EnumProcessModulesEx(self.handle,mods,c.sizeof(mods),c.byref(needed),3):raise c.WinError(c.get_last_error())
  out=[]
  for mod in mods[:needed.value//c.sizeof(w.HMODULE)]:
   text=c.create_unicode_buffer(32768);k.K32GetModuleFileNameExW(self.handle,mod,text,len(text))
   out.append(dict(base=int(mod),path=text.value))
  return out
 def regions(self):
  addr=0
  while addr<0x7fffffffffff:
   m=MBI()
   if not k.VirtualQueryEx(self.handle,c.c_void_p(addr),c.byref(m),c.sizeof(m)):break
   base=m.BaseAddress or 0;size=m.RegionSize
   if not size or base+size<=addr:break
   yield dict(base=base,size=size,state=m.State,protect=m.Protect,type=m.Type)
   addr=base+size
if __name__=='__main__':
 with Snapshot() as s:
  mods=s.modules();base=next(m['base'] for m in mods if m['path'].lower().endswith('gameassembly.dll'))
  ptrs={hex(r):hex(s.u64(base+r)) for r in [0x54dad78,0x54dada0,0x54dad80]}
  print(json.dumps(dict(gameassembly_base=hex(base),global_pointers=ptrs,modules=len(mods)),indent=2))
  table=s.u64(base+0x54dada0)
  rows=[]
  for idx in [4055,8139,16047,52947,35664,30402,17383]:
   klass=s.u64(table+idx*8);row=dict(type_index=idx,klass=hex(klass))
   if klass:
    row['class_first_320_hex']=s.read(klass,320).hex()
    try:
     fields=s.u64(klass+0x68);row['fields_ptr']=hex(fields)
     if fields:row['fields_first_160_hex']=s.read(fields,160).hex()
    except Exception as e:row['error']=str(e)
   rows.append(row)
  out=os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(__file__))),'outputs','PetitPlanet-audit','reverse','runtime-class-probe.json')
  json.dump(dict(gameassembly_base=hex(base),global_pointers=ptrs,classes=rows),open(out,'w'),indent=2)
  print(json.dumps(rows,indent=2))
