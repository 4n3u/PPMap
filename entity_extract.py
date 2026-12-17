import json,os,struct,collections,datetime
from snapshot import Snapshot
from runtime_reader import Reader,OUT
FORMATS={2:'?',3:'H',4:'b',5:'B',6:'h',7:'H',8:'i',9:'I',10:'q',11:'Q',12:'f',13:'d',0x18:'q',0x19:'Q'}
def fields(r,p,depth=0,klass=None,unboxed=False):
 if not p:return None
 klass=klass or r.s.u64(p);cl=r.cls(klass);out={'_address':hex(p),'_class':cl['namespace']+'.'+cl['name'],'_type_index':cl['type_index']}
 chain=[];c=cl
 while c:
  chain.append(c);par=int(c['parent'],16);c=r.cls(par) if par else None
 for c in reversed(chain):
  for f in c.get('fields',[]):
   o=f['offset']-(16 if unboxed else 0)
   if f.get('is_static') or o<0 or o>0x4000:continue
   addr=p+o;t=int(f['type_enum'],16);name=f['name']
   try:
    if t in FORMATS:out[name]=struct.unpack('<'+FORMATS[t],r.s.read(addr,struct.calcsize(FORMATS[t])))[0]
    elif t==14:
     v=r.s.u64(addr);n=r.s.u32(v+16) if v else 0
     out[name]=r.s.read(v+20,n*2).decode('utf-16-le') if v and n<4096 else None
    elif t==0x11:
     idx=f.get('type_index');k=r.klass(idx) if idx else 0
     out[name]=fields(r,addr,depth+1,k,True) if k and depth<2 else r.s.read(addr,16).hex()
    else:
     v=r.s.u64(addr);out[name]=hex(v)
     if v and depth<2 and (name in ['detail_','location_','spawnLocation_','treeInfo_','_entityCfg']):out[name]=fields(r,v,depth+1)
   except Exception as e:out[name]={'error':str(e)}
 return out
if __name__=='__main__':
 with Snapshot() as s:
  r=Reader(s);core=0x7001f7bb200;manager=0x7002584b2c0
  lp=s.u64(core+0x30);arr=s.u64(lp+16);n=s.u32(lp+24);data=s.read(arr+32,n*16);ids=[dict(guid=str(g),serial=ser) for g,ser,pad in struct.iter_unpack('<QII',data)]
  cp=s.u64(core+0x68);ca=s.u64(cp+16);cn=s.u32(cp+24);ptrs=struct.unpack('<'+str(cn)+'Q',s.read(ca+32,cn*8));ct=collections.Counter();clsmap={};cm=[]
  for p in ptrs:
   if not p:continue
   try:
    k=s.u64(p)
    if k not in clsmap:clsmap[k]=r.cls(k)
   except Exception as e:
    cm.append(dict(address=hex(p),error=str(e)));continue
   ct[k]+=1
   cm.append(dict(address=hex(p),klass=hex(k),type_index=clsmap[k]['type_index'],name=clsmap[k]['name']))
  scan=json.load(open(os.path.join(OUT,'objects-scan.json'),encoding='utf8'));active=set(x['guid'] for x in ids);rows=[]
  for x in scan['candidates']:
   p=int(x['address'],16)
   if x['type_index']==35044 and p>0x70000000000:
    try:
     if s.u64(p)!=r.klass(35044):continue
     row=fields(r,p);row['_in_core_entity_list']=str(row.get('guid_')) in active;rows.append(row)
    except:pass
  out=dict(captured_at=datetime.datetime.now().astimezone().isoformat(),pid=0,manager=fields(r,manager),core_address=hex(core),core_entity_count=n,core_entities=ids,component_count=cn,component_types=[dict(count=count,**clsmap[k]) for k,count in ct.items()],components=cm,entity_data=rows)
  json.dump(out,open(os.path.join(OUT,'live-entities-probe.json'),'w',encoding='utf8'),ensure_ascii=False,indent=2)
  print('entities',n,'components',cn,'types',len(ct),'proto entities',len(rows),'active',sum(x['_in_core_entity_list'] for x in rows))
  print('COMPONENTS',[(c['name'],c['type_index'],count) for k,count in ct.most_common() for c in [clsmap[k]]])
  print('LOCATIONS',json.dumps([{k:v for k,v in x.items() if k in ['_address','configId_','guid_','clientGuid_','location_','_entityCfg','hp_','treeInfo_','state_','_in_core_entity_list']} for x in rows[:8]],ensure_ascii=False,indent=2))
 