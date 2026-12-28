"""Execute the linked first-screen Reset path using a synthetic MMIO model.

No device, UART port or image output. Instant-ready modeled clock/SPI status
and digital RF register replies are not electrical or cycle-accurate proof.
"""
from __future__ import annotations
import argparse
import hashlib
import json
from pathlib import Path
import struct
import unicorn as u
from unicorn import arm_const as a
from check_diag_preinit import read_elf, FLASH_BASE, FLASH_SIZE, LIVE_ENTRY, GPIO, CRM, UART

RAM, RAM_SIZE = 0x20000000, 0xC000
SPI = 0x40003C00
PINS = [(GPIO[0], 0x100, GPIO[3], 0x40, 0x200),
        (GPIO[2], 0x80, GPIO[2], 0x100, 0x40)]
LOW = {GPIO[0]: 0, GPIO[1]: 0x800, GPIO[2]: 0x8030, GPIO[3]: 0x100}
OWNED = {GPIO[0]:0x8910, GPIO[1]:0x1c2f, GPIO[2]:0xe3f0, GPIO[3]:0x0140}
OFF = {0x33: 0, 0x36: 0x7f, 0x30: 0, 0x37: 0x1d00}
ALLOWED = {CRM + offset for offset in (0,4,8,12,16,20,32,36,48,52,64,68,160,164)}
ALLOWED |= {UART + offset for offset in (4,8,12,16,20)}
ALLOWED |= {0x40023C00, 0x40007010, 0x40003000}
ALLOWED |= {SPI + offset for offset in (0,4,12,0x1c)}
ALLOWED |= {0xE000E010,0xE000E014,0xE000E018,0xE000ED04,0xE000ED08,0xE000ED10,0xE000ED88}
ALLOWED |= {base + 4*i for base in (0xE000E180,0xE000E280) for i in range(8)}
ALLOWED |= {port+off for port in GPIO for off in (0,4,8,12,0x18,0x20,0x24,0x28)}

def require(cond, message):
    if not cond:
        raise AssertionError(message)

def run(image, symbols, fault=None):
    m = u.Uc(u.UC_ARCH_ARM, u.UC_MODE_THUMB | u.UC_MODE_MCLASS)
    m.ctl_set_cpu_model(a.UC_CPU_ARM_CORTEX_M4)
    for addr,size in ((FLASH_BASE,FLASH_SIZE),(RAM,RAM_SIZE),(0x1FFFF000,0x1000),
                      (0x40000000,0x30000),(0xE000E000,0x1000),(0xE0042000,0x1000)):
        m.mem_map(addr,size)
    m.mem_write(FLASH_BASE,image)
    m.mem_protect(FLASH_BASE,FLASH_SIZE,u.UC_PROT_READ|u.UC_PROT_EXEC)
    m.mem_protect(0x1FFFF000,0x1000,u.UC_PROT_READ)
    m.mem_write(RAM,b'\xa5'*RAM_SIZE)
    def get(addr): return int.from_bytes(m.mem_read(addr,4),'little')
    def put(addr,val): m.mem_write(addr,struct.pack('<I',val&0xffffffff))
    initial={CRM+0x30:0x01400000,CRM+0x34:0x80,CRM+0x40:0xC000,CRM+0x70:0,
             UART:0xC0,0xE000E004:3,0x40003004:3,0x40003008:0xfff,
             0x4000300C:0,0x40003010:0xfff,0x40002C00:0x7f,**LIVE_ENTRY}
    for port in GPIO:
        initial[port+0x14]=0xffff
        initial[port+0x1c]=0
    # Seed identification before read-only protection in the emulator API
    for addr,val in initial.items(): put(addr,val)
    sp,reset=struct.unpack_from('<II',image,0x2800)
    require(sp==0x200099C8 and reset==symbols['Reset']['value'],'unexpected vectors')
    m.reg_write(a.UC_ARM_REG_SP,sp)
    m.reg_write(a.UC_ARM_REG_MSP,sp)
    m.reg_write(a.UC_ARM_REG_PSP,sp)
    m.reg_write(a.UC_ARM_REG_CONTROL,0)
    status=symbols['UV98_FIRST_SCREEN_STATUS']['value']
    codes=[]; uart=bytearray(); uart_codes=[]; rf=[dict.fromkeys(OFF,0xffff) for _ in PINS]
    selected=None; bits=[]; rf_reads=0; rf_writes=0
    commands=[]; pixel_current=bytearray(); windows=[]; params=bytearray()
    last_command=None; x=None; y=None; backlight=[]; write_addresses=set()
    ended=False; pixel_bytes_seen=0; payload_sha=hashlib.sha256()
    def close_window():
        nonlocal pixel_current
        if last_command==0x2c:
            require(x is not None and y is not None,'missing LCD window')
            require(len(pixel_current)==2*(x[1]-x[0]+1)*(y[1]-y[0]+1),'wrong LCD pixel count')
            windows.append((x,y,len(pixel_current),hashlib.sha256(pixel_current).hexdigest()))
            if len(windows)>1: payload_sha.update(pixel_current)
            pixel_current=bytearray()
    def finish_params():
        nonlocal x,y
        if last_command in (0x2a,0x2b):
            require(len(params)==4,'wrong window parameter length')
            pair=struct.unpack('>HH',params)
            if last_command==0x2a: x=pair
            else: y=pair
    def status_hook(uc,access,addr,size,val,_):
        if addr==status and size==4 and val!=0:
            codes.append(val)
    def read_hook(uc,access,addr,size,val,_):
        if addr==CRM:
            now=get(addr)
            # Ready bits reflect enables, except injected never-lock case.
            lock=(1<<25) if now&(1<<24) and fault!='pll' else 0
            put(addr,(now&~((1<<25)|2))|lock|(2 if now&1 else 0))
        elif addr==CRM+8:
            now=get(addr); put(addr,(now&~12)|((now&3)<<2))
        elif addr==UART: put(addr,0xC0)
        elif addr==SPI+8:
            broken=fault=='spi' or (fault=='late-spi' and len(windows)>=1 and len(pixel_current)>=16)
            put(addr,0x10 if broken else 2)
        elif addr==GPIO[2]+0x10 and selected is not None and len(bits)>=9 and bits[0]:
            chip=selected; reg=0
            for bit in bits[:8]: reg=(reg<<1)|bit
            reg&=0x7f
            require(reg in OFF,'unexpected RF read')
            word=rf[chip][reg]
            if chip==0 and reg==0x33 and (fault=='rf' or
                    (fault=='final-rf' and len(windows)==40 and len(pixel_current)==3840)):
                word|=1
            index=len(bits)-9
            require(0<=index<16,'RF data index')
            mask=PINS[chip][4]
            put(addr,(get(addr)&~mask)|(mask if word&(1<<(15-index)) else 0))
    def write_hook(uc,access,addr,size,val,_):
        nonlocal selected,bits,rf_reads,rf_writes,last_command,params,ended,pixel_bytes_seen
        require(addr in ALLOWED and size==4,f'unexpected MMIO write {addr:#x}/{size}={val:#x}')
        write_addresses.add(addr)
        if addr==0x40003000: require(val==0xaaaa,'watchdog was configured or armed')
        if addr==UART+4:
            uart.append(val&255)
            if len(uart)%47==0:
                frame=uart[-47:]
                require(frame[:7]==b'UV98D1 ' and frame[42:43]==b'*' and frame[45:]==b'\r\n'
                        and int(frame[43:45],16)==sum(frame[:42])&255,'bad wire frame')
                code=int(frame[7:15],16); uart_codes.append(code)
                if code==0x214 or code in (0xe503,0xe507,0xe508,0xe50a,0xe50b):
                    ended=True; m.emu_stop()
        for port in GPIO:
            off=addr-port
            pins=OWNED[port]
            if off in (0,4,8,12,0x20,0x24):
                if off==4: mask=pins
                elif off in (0,8,12): mask=sum(3<<(2*i) for i in range(16) if pins&(1<<i))
                elif off==0x20 and port==GPIO[1]: mask=(15<<12)|(15<<20)
                elif off==0x24 and port==GPIO[0]: mask=15<<12
                else: mask=0
                require((get(addr)^val)&~mask==0,'unowned GPIO configuration changed')
            if off in (0x18,0x28): require(val&~pins==0,'unowned latch request')
            if addr not in (port+0x18,port+0x28): continue
            high=addr==port+0x18; old=get(port+0x14)
            new=old|val if high else old&~val
            if port==GPIO[1] and not high:
                require(val&0x1000==0,'NOR chip selected')
            if high:
                require(val&LOW[port]==0,'RF/audio gate requested high')
                if port==GPIO[0] and val&0x10:
                    close_window()
                    require(len(windows)==41,'backlight before 41 complete windows')
                    backlight.append(len(windows))
            for chip,(cp,cm,ck,km,dm) in enumerate(PINS):
                if port==cp and val&cm:
                    if not high:
                        require(selected is None,'nested RF select')
                        require(all(get(g+0x14)&mask==0 for g,mask in LOW.items()),'RF select before low requests')
                        selected=chip; bits=[]
                    elif selected==chip:
                        require(len(bits)==24,f'RF transaction edges: {len(bits)}')
                        reg=0
                        for bit in bits[:8]: reg=(reg<<1)|bit
                        if reg&0x80:
                            require(reg&0x7f in OFF,'unexpected RF read')
                            rf_reads+=1
                        else:
                            word=0
                            for bit in bits[8:]: word=(word<<1)|bit
                            require(reg in OFF and word==OFF[reg], f'non-off RF request {reg:#x}={word:#x}')
                            rf[chip][reg]=word; rf_writes+=1
                        selected=None; bits=[]
                if selected==chip and port==ck and high and val&km and not old&km:
                    bits.append(int(bool(get(GPIO[2]+0x14)&dm)))
            put(port+0x14,new)
        if addr==SPI+12:
            require(get(GPIO[0]+0x14)&0x8000==0,'SPI byte with LCD CS high')
            require(all(get(port+0x14)&mask==0 for port,mask in LOW.items()),'LCD byte with RF gate high')
            require(0x212 in codes,'LCD byte before RF readback')
            require(0<=val<=255,'non-byte LCD word')
            if get(GPIO[2]+0x14)&0x2000==0:
                finish_params(); close_window()
                last_command=val; commands.append(val); params=bytearray()
            elif last_command==0x2c:
                pixel_current.append(val); pixel_bytes_seen+=1
            else:
                params.append(val)
    for start,end in ((0x40000000,0x4002ffff),(0xE000E000,0xE000Efff)):
        m.hook_add(u.UC_HOOK_MEM_WRITE,write_hook,begin=start,end=end)
    # Hook modeled dynamic reads only: broad read callbacks on Cortex-M
    # IT-block loads produce duplicate branch-target execution in Unicorn 2.1.4.
    for reg in (CRM,CRM+8,UART,SPI+8,GPIO[2]+0x10):
        m.hook_add(u.UC_HOOK_MEM_READ,read_hook,begin=reg,end=reg+3)
    m.hook_add(u.UC_HOOK_MEM_WRITE,status_hook,begin=status,end=status+3)
    m.emu_start(reset,0,timeout=120_000_000,count=400_000_000)
    require(ended,f'no terminal report: PC={m.reg_read(a.UC_ARM_REG_PC):#x}, codes={codes}')
    expected={None:[0x210,0x211,0x212,0x213,0x214],
              'pll':[0x210,0xe503],
              'rf':[0x210,0x211,0xe507],
              'spi':[0x210,0x211,0x212,0xe508],
              'late-spi':[0x210,0x211,0x212,0x213,0xe50b],
              'final-rf':[0x210,0x211,0x212,0x213,0xe50a]}[fault]
    require(codes==expected,f'status sequence {codes} vs {expected}')
    require(uart_codes==[0x300,0x301,0x302,1,0x303,0x306,0x304,0x305,2,3]+expected,'wire events differ')
    require(pixel_bytes_seen=={None:307200,'pll':0,'rf':0,'spi':0,'late-spi':153616,'final-rf':307200}[fault],'unexpected pixel transfer extent')
    require(bool(backlight)==(fault is None),'unexpected backlight')
    if fault is None:
        require(windows[0][:3]==((0,239),(0,319),153600),'clear window geometry')
        require(windows[0][3]==hashlib.sha256(bytes(153600)).hexdigest(),'clear not black')
        require([w[:3] for w in windows[1:]]==[((0,239),(i,i+7),3840) for i in range(0,320,8)],'row tiling differs')
        require(payload_sha.hexdigest()=='f25642d30313c815f38f6032dd9379a12ac66a86c88f6cd6f0882a8b87813385',
                'ARM stream differs from host preview row painter')
    return {'fault':fault,'status':[hex(c) for c in codes],'rf_reads':rf_reads,'rf_off_writes':rf_writes,
            'closed_lcd_windows':len(windows),'lcd_pixel_bytes_seen':pixel_bytes_seen,
            'first_frame_sha256':payload_sha.hexdigest() if not fault else None,
            'backlight_requests':backlight,'mmio_write_addresses':len(write_addresses),
            'hardware_qualified':False,'flash_authorized':False}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('elf',type=Path)
    parser.add_argument('--case',choices=['ok','pll','rf','spi','late-spi','final-rf'])
    args=parser.parse_args()
    data,image,symbols=read_elf(args.elf)
    cases=[None,'pll','rf','spi','late-spi','final-rf'] if not args.case else [None if args.case=='ok' else args.case]
    print(json.dumps({'elf_sha256':hashlib.sha256(data).hexdigest(),'cases':[run(image,symbols,case) for case in cases]},indent=2))
if __name__=='__main__': main()
