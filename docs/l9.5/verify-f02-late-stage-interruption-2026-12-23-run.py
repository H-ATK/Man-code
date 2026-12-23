import os, time, socket, subprocess, datetime
T = os.path.join(os.environ['TEMP'], 'f04-vm', 'late')
QEMU = r'C:\Program Files\qemu\qemu-system-x86_64.exe'
OV = os.path.join(T, 'overlay-late2.qcow2')
LOG = os.path.join(T, 'late2-run.log')
PORT = 4794
def w(s):
    print(s, flush=True)
    with open(LOG, 'a', encoding='utf-8') as f: f.write(s + '\n')
def find_q():
    out = subprocess.run(['powershell','-NoProfile','-Command',"Get-CimInstance Win32_Process | Where-Object { $_.Name -eq 'qemu-system-x86_64.exe' -and $_.CommandLine -match 'overlay-late2' } | ForEach-Object { $_.ProcessId }"], capture_output=True, text=True).stdout
    return [int(x) for x in out.split() if x.strip().isdigit()]
def boot():
    args = [QEMU, '-accel','tcg','-cpu','max','-m','4096','-smp','2','-drive', f'file={OV},if=virtio,format=qcow2','-nic','none','-display','none','-serial',f'tcp:127.0.0.1:{PORT},server=on,wait=off','-monitor','none']
    return subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
def connect():
    for _ in range(60):
        try:
            s = socket.create_connection(('127.0.0.1', PORT), timeout=2); s.close(); break
        except Exception: time.sleep(0.5)
    s = socket.create_connection(('127.0.0.1', PORT), timeout=10); s.settimeout(1.5)
    return s
def read_until(s, marker: bytes, timeout, login=True):
    buf = b''; end = time.time() + timeout; u = p = False
    while time.time() < end:
        try:
            d = s.recv(65536)
            if not d: return False, buf
            buf += d
            with open(LOG, 'a', encoding='utf-8') as f: f.write(d.decode('utf-8', 'replace'))
        except socket.timeout:
            pass
        low = buf[-5000:].lower()
        if login and b'login:' in low and not u:
            time.sleep(0.3); s.sendall(b'root\n'); u = True
        elif login and b'password:' in low and not p:
            time.sleep(0.3); s.sendall(b'man123\n'); p = True
        if marker in buf: return True, buf
    return False, buf
open(LOG, 'w', encoding='utf-8').close()
# boot1: start install, hard-kill at late stage
w(f"[{datetime.datetime.now().strftime('%H:%M:%S')}] boot1")
proc = boot(); s = connect()
ok, _ = read_until(s, b'# ', 420)
s.sendall(b'stty -echo; echo LOGIN1_OK\n')
read_until(s, b'LOGIN1_OK', 30)
size0 = os.path.getsize(OV)
s.sendall(b'(HOME=/root sh /opt/late/pkg/install.sh --prefix /opt/man-late >/tmp/inst.log 2>&1; echo $? >/tmp/inst.rc) & echo BG_STARTED\n')
ok, _ = read_until(s, b'BG_STARTED', 30)
w(f"[{datetime.datetime.now().strftime('%H:%M:%S')}] install started; overlay0={size0}")
killed = False; t0 = time.time(); size = size0
while time.time() - t0 < 90:
    time.sleep(0.5)
    try: size = os.path.getsize(OV)
    except Exception: pass
    if size - size0 > 480 * 1024 * 1024:
        w(f"[{datetime.datetime.now().strftime('%H:%M:%S')}] growth={round((size-size0)/1024/1024)}MB at {round(time.time()-t0,1)}s -> hard kill qemu")
        for pid in find_q(): subprocess.run(['powershell','-NoProfile','-Command', f'Stop-Process -Id {pid} -Force -ErrorAction SilentlyContinue'])
        killed = True; break
w(f"[{datetime.datetime.now().strftime('%H:%M:%S')}] kill loop done killed={killed} growth={round((os.path.getsize(OV)-size0)/1024/1024)}MB")
try: s.close()
except Exception: pass
for pid in find_q(): subprocess.run(['powershell','-NoProfile','-Command', f'Stop-Process -Id {pid} -Force -ErrorAction SilentlyContinue'])
try: proc.wait(timeout=8)
except Exception: proc.kill()
time.sleep(3)
# boot2: inspect + recover
w(f"[{datetime.datetime.now().strftime('%H:%M:%S')}] boot2")
proc = boot(); s = connect()
ok, _ = read_until(s, b'# ', 420)
s.sendall(b'stty -echo; echo LOGIN2_OK\n'); read_until(s, b'LOGIN2_OK', 30)
inspect = ("echo REC_BEGIN; echo ---OPT; ls -la /opt/man-late 2>&1; echo ---LIB; ls -la /opt/man-late/lib/man 2>&1 | head -14; echo ---RC; cat /tmp/inst.rc 2>&1; echo ---LOG; tail -6 /tmp/inst.log 2>&1; echo ---STATE; "
           "if [ -e /opt/man-late/bin/lanc ]; then echo -n 'bin/lanc=YES '; else echo -n 'bin/lanc=NO '; fi; if [ -e /opt/man-late/lib/man ]; then echo -n 'lib/man=YES '; else echo -n 'lib/man=NO '; fi; if [ -f /opt/man-late/lib/man/install-manifest.json ]; then echo 'manifest=YES'; else echo 'manifest=NO'; fi; echo REC_INSPECT_END\n")
s.sendall(inspect.encode()); read_until(s, b'REC_INSPECT_END', 60)
steps = [
 ('PLAIN_UNINSTALL', 'PLAIN_END', 'HOME=/root sh /opt/late/pkg/install.sh --uninstall --prefix /opt/man-late >/tmp/plain.log 2>&1; echo PLAIN_RC=$?; grep -E "Refusing|partial|--uninstall --force|--clean-partial" /tmp/plain.log | head -2; echo -n "STATE "; if [ -e /opt/man-late/bin/lanc ]; then echo -n "bin/lanc=YES "; else echo -n "bin/lanc=NO "; fi; if [ -e /opt/man-late/lib/man ]; then echo "lib/man=YES"; else echo "lib/man=NO"; fi; echo PLAIN_END'),
 ('CLEAN_PARTIAL', 'CLEAN_END', 'echo keep-me > /opt/user-keep-late.txt; HOME=/root sh /opt/late/pkg/install.sh --clean-partial --prefix /opt/man-late >/tmp/cp.log 2>&1; echo CLEAN_RC=$?; grep -E "forced cleanup|removing|cleaned" /tmp/cp.log | head -2; echo -n "STATE "; if [ -e /opt/man-late/bin/lanc ]; then echo -n "bin/lanc=YES "; else echo -n "bin/lanc=NO "; fi; if [ -e /opt/man-late/lib/man ]; then echo -n "lib/man=YES "; else echo -n "lib/man=NO "; fi; echo "USERKEEP=$(cat /opt/user-keep-late.txt 2>/dev/null)"; echo CLEAN_END'),
 ('VALID_INSTALL', 'VI_END', 'HOME=/root sh /opt/late/pkg/install.sh --prefix /opt/man-late >/tmp/vi.log 2>&1; echo VI_RC=$?; grep -E "payload validation|post-install" /tmp/vi.log | head -2; /opt/man-late/bin/lanc --version 2>&1 | head -1; /opt/man-late/bin/lanc doctor 2>&1 | grep -E "errors|warnings" | tail -1; echo VI_END'),
 ('UNINSTALL', 'UN_END', 'HOME=/root sh /opt/late/pkg/install.sh --uninstall --prefix /opt/man-late >/tmp/un.log 2>&1; echo UN_RC=$?; echo -n "STATE "; if [ -e /opt/man-late/bin/lanc ]; then echo -n "bin/lanc=YES "; else echo -n "bin/lanc=NO "; fi; if [ -e /opt/man-late/lib/man ]; then echo "lib/man=YES"; else echo "lib/man=NO"; fi; echo "USERKEEP=$(cat /opt/user-keep-late.txt 2>/dev/null)"; echo UN_END'),
]
for name, mk, c in steps:
    w(f"--- {name} ---")
    s.sendall((c + '\n').encode())
    ok, _ = read_until(s, mk.encode(), 240)
    w(f"[{name} marker={ok}]")
s.close(); time.sleep(2)
for pid in find_q(): subprocess.run(['powershell','-NoProfile','-Command', f'Stop-Process -Id {pid} -Force -ErrorAction SilentlyContinue'])
try: proc.wait(timeout=8)
except Exception: proc.kill()
w('late2 done')
