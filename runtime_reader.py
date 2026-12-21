import os,struct,json,csv,sys,gzip
from snapshot import Snapshot
from decode_metadata import typeinfo, set_metadata_hint
import game_profile
OUT=os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(__file__))),'outputs','PetitPlanet-audit','reverse')
PTRMASK=(1<<55)-1
TYPE_NAMES={1:'void',2:'bool',3:'char',4:'sbyte',5:'byte',6:'int16',7:'uint16',8:'int32',9:'uint32',10:'int64',11:'uint64',12:'float',13:'double',14:'string',0x18:'intptr',0x19:'uintptr',0x1c:'object'}
# International (HoYoPlay / pchoyoverse) 1.0.0 is the same game revision, but
# its IL2CPP image is laid out differently. The metadata/type-table slots
# moved, the field records carry pointer tags in their high bits, and field
# offsets use a different XOR mask. Keep the build-specific constants here.
INTL_METADATA_SLOT=0x54d9360
INTL_TYPE_TABLE_SLOT=0x54d9388
INTL_FIELD_MASK=0x698ab0f2
INTL_STATIC_OFFSET_MIN=0x100000
INTL_TYPE_TABLE_BASE=0x18f4ed4
SCHEMA_TYPES_PATH=os.path.join(os.path.dirname(os.path.abspath(__file__)),'state','schema-types.json.gz')
SCHEMA_TYPES_LEGACY=os.path.join(os.path.dirname(os.path.abspath(__file__)),'state','schema-types.json')
KNOWN_TYPE_NAMES={
 2436:('miHoYo.HYG.Entities','EntityManagerCore'),
 35044:('Proto','EntityData'),29948:('Proto','PlayerSyncData'),
 4254:('miHoYo.HYG.Entities','EntityFastDataCache'),30402:('Proto','TreeInfo'),
 1674:('miHoYo.HYG.HYGCamera','HYGCameraManager'),
 13991:('miHoYo.HYG.Entities','FishingRod'),15871:('miHoYo.HYG.Entities','FishingDragTask'),
 4055:('miHoYo.HYG.Entities','EntityManager'),
}
def _load_type_names():
 """Use the domestic schema name list on the international build. Type
 indices are identical between the two clients; only the encrypted metadata
 layout differs, so class/field names still agree."""
 try:
  if os.path.exists(SCHEMA_TYPES_PATH):
   with gzip.open(SCHEMA_TYPES_PATH,'rt',encoding='utf8') as f:rows=json.load(f)
  else:
   with open(SCHEMA_TYPES_LEGACY,encoding='utf8') as f:rows=json.load(f)
  return {int(r['type_index']):(r.get('namespace','') or '',r.get('name','') or '') for r in rows}
 except Exception:
  return {}
class Reader:
 def __init__(self,s):
  self.s=s
  modules=s.modules()
  gameassembly=next(m for m in modules if m['path'].lower().endswith('gameassembly.dll'))
  self.base=gameassembly['base']
  # Let the metadata decoder locate global-metadata.dat beside the running game,
  # so a release is not tied to the build machine's install path.
  set_metadata_hint(gameassembly['path'])
  self.intl=False
  metadata=table=0
  profile=game_profile.get_profile()
  if profile=='international':
   self.intl=True
   metadata=s.u64(self.base+INTL_METADATA_SLOT)
   table=s.u64(self.base+INTL_TYPE_TABLE_SLOT)
  elif profile=='domestic':
   metadata=s.u64(self.base+0x54dad78);table=s.u64(self.base+0x54dada0)
  else:
   try:
    metadata=s.u64(self.base+0x54dad78);table=s.u64(self.base+0x54dada0)
   except Exception:
    pass
   if not metadata or not table:
    self.intl=True
    metadata=s.u64(self.base+INTL_METADATA_SLOT)
    table=s.u64(self.base+INTL_TYPE_TABLE_SLOT)
  self.metadata=metadata;self.table=table
  self.classes=struct.unpack('<'+str(0xf156)+'Q',s.read(self.table,0xf156*8));self.cache={}
  # Array element-size slot sits three words later in the international class
  # layout (verified by pointer arrays=8, tile=9 and heightmap=2).
  self.element_size_offset=0x11c if self.intl else 0x116
  self.type_names=_load_type_names() if self.intl else {}
 def _type_name(self,idx):
  if self.intl:
   if idx in KNOWN_TYPE_NAMES:
    return KNOWN_TYPE_NAMES[idx]
   ns,name=self.type_names.get(idx,('','Type#'+str(idx)))
   return ns,name
  ti=typeinfo(idx)
  return ti.get('namespace',''),ti.get('name','')
 def _intl_field_name(self,raw):
  """International fields store the name either as a C string pointer in the
  low 48 bits or as a tagged symbol (top bit set). Plaintext examples are
  `_count`, `guid_`; component/terrain internals use symbol tags."""
  ptr=raw&((1<<48)-1)
  try:
   data=self.s.read(ptr,128)
  except Exception:
   data=b''
  if data:
   value=data.split(b'\0',1)[0]
   try:
    text=value.decode('utf8')
    if text and len(text)<=120 and all(ord(ch)>=32 and ord(ch)!=127 for ch in text):
     return text
   except Exception:
    pass
  if raw>>63:return '<symbol:'+hex(raw)+'>'
  return '<unresolved:'+hex(raw)+'>'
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
  if self.intl:
   tdef=q(0xb8);idx=(tdef-self.metadata-INTL_TYPE_TABLE_BASE)//92
   ns,name=self._type_name(idx)
   # The international class layout has a 2-byte field-count shift and moves
   # the fields pointer; class names/parents are hardened, so keep parent empty
   # to avoid a self-referential inheritance chain in entity_extract.
   row=dict(address=hex(ptr),name=name,namespace=ns,type_index=idx,
            parent='0x0',instance_size=struct.unpack_from('<H',b,0x14)[0],field_count=struct.unpack_from('<H',b,0x116)[0],
            method_count=struct.unpack_from('<H',b,0x112)[0],fields_address=hex(q(0x60)),static_fields=hex(q(0xd8)))
   self.cache[ptr]=row
   if details:
    fields=[];fp=q(0x60);count=row['field_count']
    if fp and count<2000:
     data=self.s.read(fp,count*32)
     for i in range(count):
      raw_type,raw_name,raw_parent,raw_offset=struct.unpack_from('<4Q',data,i*32)
      offset=(raw_offset&0xffffffff)^INTL_FIELD_MASK
      item=dict(index=i,name=self._intl_field_name(raw_name),
                offset_encoded=hex(raw_offset&0xffffffff),offset=offset,
                type_pointer=hex(raw_type),type_enum='0x0',type_name='',
                is_static=offset>=INTL_STATIC_OFFSET_MIN)
      fields.append(item)
     row['fields']=fields
   return row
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
   idx=(value-self.metadata-(INTL_TYPE_TABLE_BASE if self.intl else 0x3251d84))//92
   if 0<=idx<0xf156:
    if self.intl:
     ns,name=self._type_name(idx);out.update(type_name=ns+'.'+name,type_index=idx)
    else:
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
