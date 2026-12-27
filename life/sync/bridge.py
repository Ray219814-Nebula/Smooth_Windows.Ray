"""Single-user LAN bridge. Never put the generated pairing file in source control."""
import argparse, datetime as dt, hashlib, hmac, ipaddress, json, os, re, secrets, ssl, threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from cryptography import x509
from cryptography.hazmat.primitives import hashes, serialization as ser
from cryptography.hazmat.primitives.asymmetric import ec

def atomic(p, data):
    tmp = p.with_suffix('.new')
    tmp.write_bytes(data)
    os.replace(tmp, p)

def valid(t):
    return (isinstance(t, dict) and {'id','title','due','rev','by','done'}<=set(t)
            and set(t)<={'id','title','due','rev','by','done','kind','minutes','place','before','start','end','items'}
            and t.get('kind','chore') in ('chore','focus')
            and type(t.get('minutes',10)) is int and 1<=t.get('minutes',10)<=1440
            and t.get('place','室内') in ('室内','外出')
            and isinstance(t.get('before',''),str) and re.fullmatch(r'(?:[0-9]{4}-[0-9]{2}-[0-9]{2})?',t.get('before',''))
            and (t.get('kind')!='focus' or (type(t.get('start')) is int and type(t.get('end')) is int
                 and 0<t['start']<t['end']<10**14 and isinstance(t.get('items'),list) and len(t['items'])<=40
                 and all(isinstance(i,dict) and set(i)=={'text','checked'} and type(i['checked']) is bool
                         and isinstance(i['text'],str) and 0<len(i['text'])<=100 for i in t['items'])))
            and isinstance(t['id'],str) and re.fullmatch('[a-zA-Z0-9-]{1,64}',t['id'])
            and isinstance(t['title'],str) and 0<len(t['title'])<=100
            and type(t['done']) is bool and t['by'] in ('pc','phone')
            and all(type(t[k]) is int and 0<=t[k]<10**14 for k in ('rev','due')))

def rank(t):
    return t['done'], t['rev'], t['by']

lock=threading.Lock()
def merge(folder, changes):
    if not isinstance(changes,list) or len(changes)>4096 or not all(valid(t) for t in changes):
        raise ValueError()
    with lock:
        rows={}
        for p in folder.glob('*.json'):
            v=json.loads(p.read_bytes())
            if valid(v) and (v['id'] not in rows or rank(v)>rank(rows[v['id']])):
                rows[v['id']]=v
        for t in changes:
            old=rows.get(t['id'])
            if t['by']=='phone' and (not old or rank(t)>rank(old)):
                atomic(folder/(t['id']+'.phone.json'),json.dumps(t).encode())
                rows[t['id']]=t
        return list(rows.values())

class Handler(BaseHTTPRequestHandler):
    def log_message(self,*args): pass
    def do_POST(self):
        if self.path!='/v1/sync' or not hmac.compare_digest(self.headers.get('Authorization','').encode(),self.server.auth):
            return self.send_error(403)
        try:
            n=int(self.headers.get('Content-Length','0'))
            if not 0<n<=2097152: raise ValueError()
            body=json.dumps(merge(self.server.folder,json.loads(self.rfile.read(n)))).encode()
        except (ValueError,TypeError,RecursionError):
            return self.send_error(400)
        self.send_response(200)
        self.send_header('Content-Type','application/json')
        self.send_header('Content-Length',str(len(body)))
        self.end_headers()
        self.wfile.write(body)

class Server(ThreadingHTTPServer):
    request_queue_size=12
    def get_request(self):
        conn, address=super().get_request()
        conn.settimeout(6)
        return self.tls.wrap_socket(conn,server_side=True,do_handshake_on_connect=False),address
    def handle_error(self, request, client_address): pass

def setup(host,root,port=48631):
    ip=ipaddress.IPv4Address(host)
    if not ip.is_private or ip.is_unspecified or ip.is_link_local: raise ValueError('Use a private WLAN address')
    folder=root/'tasks'
    folder.mkdir(parents=True,exist_ok=True)
    keyfile=root/'server.pem'
    if not keyfile.exists():
        key=ec.generate_private_key(ec.SECP256R1())
        atomic(keyfile,key.private_bytes(ser.Encoding.PEM,ser.PrivateFormat.PKCS8,ser.NoEncryption()))
    key=ser.load_pem_private_key(keyfile.read_bytes(),password=None)
    name=x509.Name([x509.NameAttribute(x509.NameOID.COMMON_NAME,'Smooth Life')])
    now=dt.datetime.now(dt.timezone.utc)
    cert=(x509.CertificateBuilder().subject_name(name).issuer_name(name).public_key(key.public_key())
          .serial_number(x509.random_serial_number()).not_valid_before(now-dt.timedelta(days=1))
          .not_valid_after(now+dt.timedelta(days=365)).add_extension(x509.SubjectAlternativeName([x509.IPAddress(ip)]),False)
          .sign(key,hashes.SHA256()))
    tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    tls.minimum_version=ssl.TLSVersion.TLSv1_2
    atomic(root/'cert.pem',cert.public_bytes(ser.Encoding.PEM))
    tls.load_cert_chain(root/'cert.pem',keyfile)
    token=root/'token'
    if not token.exists(): atomic(token,secrets.token_urlsafe(32).encode())
    pair=dict(url=f'https://{host}:{port}/v1/sync',token=token.read_text(),
              pin=hashlib.sha256(key.public_key().public_bytes(ser.Encoding.DER,ser.PublicFormat.SubjectPublicKeyInfo)).hexdigest())
    srv=Server((host,port),Handler)
    srv.folder,srv.auth,srv.tls=folder,('Bearer '+pair['token']).encode(),tls
    return srv,pair

if __name__=='__main__':
    ap=argparse.ArgumentParser()
    ap.add_argument('host')
    ap.add_argument('pair',type=Path)
    ap.add_argument('--root',type=Path,default=Path(os.getenv('LOCALAPPDATA','.'))/'Smooth'/'life')
    args=ap.parse_args()
    server,pair=setup(args.host,args.root)
    atomic(args.pair,json.dumps(pair).encode())
    print('Life ready:', pair['url'],flush=True)
    server.serve_forever()
