import os,struct,json,csv,sys
from snapshot import Snapshot
from decode_metadata import typeinfo, set_metadata_hint
OUT=os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(__file__))),'outputs','PetitPlanet-audit','reverse')
PTRMASK=(1<<55)-1
TYPE_NAMES={1:'void',2:'bool',3:'char',4:'sbyte',5:'byte',6:'int16',7:'uint16',8:'int32',9:'uint32',10:'int64',11:'uint64',12:'float',13:'double',14:'string',0x18:'intptr',0x19:'uintptr',0x1c:'object'}
class Reader:
 def __init__(self,s):
  self.s=s
  modules=s.modules()
  gameassembly=next(m for m in modules if m['path'].lower().endswith('gameassembly.dll'))
  self.base=gameassembly['base']
  # Let the metadata decoder locate global-metadata.dat beside the running game,
  # so a release is not tied to the build machine's install path.
  set_metadata_hint(gameassembly['path'])
  self.metadata=s.u64(self.base+0x54dad78);self.table=s.u64(self.base+0x54dada0)
  self.classes=struct.unpack('<'+str(0xf156)+'Q',s.read(self.table,0xf156*8));self.cache={}
 def string(self,tag):
  if not tag:return ''
  if tag>>63:return '<symbol:'+hex(tag)+'>'
  size=tag>>55;ptr=tag&PTRMASK
  try:
   if not size:data=self.s.read(ptr,128).split(b'\0')[0]
   else:data=self.s.read(ptr,size)
   return data.decode('utf8')
  except:return '<unresolved:'+hex(tag)+'>'
 def klass(self,idx):return self.classes[idx]
 def cls(self,ptr,details=True):
  if not ptr:return None
  if ptr in self.cache and (not details or 'fields' in self.cache[ptr]):return self.cache[ptr]
  b=self.s.read(ptr,0x128)
  q=lambda o:struct.unpack_from('<Q',b,o)[0]
  tdef=q(0xb8);idx=(tdef-self.metadata-0x3251d84)//92
  row=dict(address=hex(ptr),name=self.string(q(0xd0)),namespace=self.string(q(0xe0)),type_index=idx,
           parent=hex(q(0x70)),instance_size=struct.unpack_from('<H',b,0x14)[0],field_count=struct.unpack_from('<H',b,0x118)[0],
           method_count=struct.unpack_from('<H',b,0x114)[0],fields_address=hex(q(0x68)),static_fields=hex(q(0xd8)))
  self.cache[ptr]=row
  if details:
   fields=[];fp=q(0x68);count=row['field_count']
   if fp and count<2000:
    data=self.s.read(fp,count*32)
    for i in range(count):
     raw_type,parent,name,offset,zero=struct.unpack_from('<QQQII',data,i*32)
     item=dict(index=i,name=self.string(name),offset_encoded=hex(offset),offset=offset^0x1eddc48c,type_pointer=hex(raw_type^0x3d99aa0d45114c2b))
     try:item.update(self.typeinfo(raw_type^0x3d99aa0d45114c2b))
     except Exception as e:item['type_error']=str(e)
     fields.append(item)
   row['fields']=fields
  return row
 def typeinfo(self,ptr,depth=0):
  if depth>3:return dict(type_name='...')
  data=self.s.read(ptr,16);value,attrs,t,mods=struct.unpack('<QHBB',data[:12]);out=dict(type_enum=hex(t),attributes=hex(attrs),is_static=bool(attrs&0x10),is_literal=bool(attrs&0x40),type_data=hex(value))
  if t in TYPE_NAMES:out['type_name']=TYPE_NAMES[t]
  elif t in [0x11,0x12]:
   idx=(value-self.metadata-0x3251d84)//92
   if 0<=idx<0xf156:
    ti=typeinfo(idx);out.update(type_name=ti['namespace']+'.'+ti['name'],type_index=idx)
   else:out['type_name']='class?'+hex(value)
  elif t==0x1d:
   child=self.typeinfo(value,depth+1);out['type_name']=child['type_name']+'[]';out['element']=child
  elif t==0x15:
   gc=self.s.read(value,32);gtype,inst,minst,cls=struct.unpack('<4Q',gc)
   child=self.typeinfo(gtype,depth+1);out['generic_class']=hex(cls)
   args=[]
   if inst:
    ib=self.s.read(inst,16);argc=struct.unpack_from('<I',ib,0)[0];argv=struct.unpack_from('<Q',ib,8)[0]
    if 0<argc<20:
     for arg in struct.unpack('<'+str(argc)+'Q',self.s.read(argv,8*argc)):args.append(self.typeinfo(arg,depth+1)['type_name'])
   out['type_name']=child.get('type_name','generic')+'<'+','.join(args)+'>'
  else:out['type_name']='kind '+hex(t)
  return out
 def objectclass(self,ptr):
  return self.cls(self.s.u64(ptr),False)
if __name__=='__main__':
 indices=[4055,8139,16047,22100,22345,11254,3103,17383,52947]
 with Snapshot() as s:
  r=Reader(s);out=[]
  for idx in indices:
   ptr=r.klass(idx);chain=[]
   for _ in range(6):
    if not ptr:break
    item=r.cls(ptr);chain.append(item);ptr=int(item['parent'],16)
   out.append(dict(requested_type_index=idx,chain=chain))
  json.dump(out,open(os.path.join(OUT,'runtime-layouts.json'),'w',encoding='utf8'),ensure_ascii=False,indent=2)
  for requested in out:
   print('TARGET',requested['requested_type_index'])
   for cl in requested['chain']:
    print(cl['namespace'],cl['name'],'klass',cl['address'],'fields',cl['field_count'],'static',cl['static_fields'])
    for f in cl['fields']:print(' ',f['name'],hex(f['offset']),f.get('type_name'), 'static' if f.get('is_static') else '', 'literal' if f.get('is_literal') else '')
