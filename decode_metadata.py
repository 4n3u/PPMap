import os,struct,json,csv,re
ROOT=os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OUT=os.path.join(ROOT,'outputs','PetitPlanet-audit','reverse')
os.makedirs(OUT,exist_ok=True)
DATA=open(r'H:\PetitPlanet Game\PetitPlanet_Data\il2cpp_data\Metadata\global-metadata.dat','rb').read()
MASK=(1<<64)-1
def u32(p):return struct.unpack_from('<I',DATA,p)[0]
def u64(p):return struct.unpack_from('<Q',DATA,p)[0]
def u16(p):return struct.unpack_from('<H',DATA,p)[0]
def decoded_string(s):
 s&=MASK
 if s==0xffffffff or s>>63:return ''
 n=(s>>24)&255;offset=0x169fe8+(s&0xffffff)
 if offset+(n+7)//8*8>len(DATA):raise ValueError('string bounds')
 seed=((s>>32)^s)&0xffffffff
 out=bytearray()
 for i in range((n+7)//8):
  v=(seed*0x72CCD3F03E390400)&MASK
  v^=0x011D229A740608E4
  v=(v*0xAAC63EBF49472B80)&MASK
  v=(v+(0x542FD7FD5AA82566 if i==0 else 0x6DF5343A9F85232F))&MASK
  out.extend(struct.pack('<Q',u64(offset+8*i)^v))
  seed=(seed+0x44DCFDC9)&0xffffffff
 return bytes(out[:n]).decode('utf8')
def typeinfo(i):
 p=0x3251d84+i*92
 name=decoded_string(u64(p+0x34)^0x76BEE8EE15420ED5)
 ns=decoded_string((u64(p+0x0c)+0xC414C49392B74D9A)&MASK)
 return dict(type_index=i,name=name,namespace=ns,metadata_offset=hex(p))
if __name__=='__main__':
 rows=[];errors=[]
 for i in range(0xf156):
  try:rows.append(typeinfo(i))
  except Exception as e:errors.append(dict(type_index=i,error=str(e)))
 with open(os.path.join(OUT,'decoded-types.csv'),'w',encoding='utf-8-sig',newline='') as f:
  w=csv.DictWriter(f,fieldnames=['type_index','namespace','name','metadata_offset']);w.writeheader();w.writerows(rows)
 selected=[x for x in rows if re.search('Avatar|Player|Entity|Transform|Mango|Gather|Plant|Mineral|Stamina|Terrain|Scene|Fruit|Tree',x['name'],re.I)]
 json.dump(selected,open(os.path.join(OUT,'position-related-types.json'),'w',encoding='utf8'),ensure_ascii=False,indent=2)
 json.dump(dict(decoded=len(rows),errors=errors),open(os.path.join(OUT,'metadata-decode-status.json'),'w',encoding='utf8'),ensure_ascii=False,indent=2)
 print(json.dumps(dict(decoded=len(rows),errors=errors[:5],samples=rows[:15],interesting_count=len(selected),interesting_sample=selected[:30]),ensure_ascii=False,indent=2))
