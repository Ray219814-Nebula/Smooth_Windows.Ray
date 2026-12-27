import json,ssl,threading,tempfile,unittest,urllib.request,urllib.error
from pathlib import Path
from bridge import setup

class SyncTest(unittest.TestCase):
    def test_lifecycle(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d)
            srv,pair=setup('127.0.0.1',root,0)
            threading.Thread(target=srv.serve_forever,daemon=True).start()
            try:
                ctx=ssl.create_default_context(cafile=str(root/'cert.pem'))
                client=urllib.request.build_opener(urllib.request.ProxyHandler({}),urllib.request.HTTPSHandler(context=ctx))
                def send(rows,key=pair['token']):
                    req=urllib.request.Request('https://127.0.0.1:%d/v1/sync'%srv.server_port,
                        data=json.dumps(rows).encode(),headers={'Authorization':'Bearer '+key})
                    return json.load(client.open(req,timeout=5))
                with self.assertRaises(urllib.error.HTTPError) as deny: send([],'wrong')
                self.assertEqual(403,deny.exception.code)
                task=dict(id='laundry',title='晾衣服',due=3000000,rev=1,by='phone',done=False)
                self.assertEqual(send([task]),[task])
                self.assertEqual(send([task]),[task])
                pc=root/'tasks'/'laundry.pc.json'
                delayed=dict(task,by='pc',due=3900000,rev=2)
                pc.write_text(json.dumps(delayed))
                self.assertEqual(send([task]),[delayed])
                done=dict(task,done=True,rev=3)
                self.assertEqual(send([done]),[done])
                self.assertEqual(send([dict(task,rev=4)]),[done])
                pc.write_text(json.dumps(dict(delayed,done=True,rev=5)))
                self.assertEqual(send([task])[0]['by'],'pc')
                block=dict(task,id='f',kind='focus',start=100,end=200,items=[dict(text='read',checked=False)],due=0)
                chore=dict(task,id='x',kind='chore',before='2026-12-28',place='室内',minutes=10)
                res={v['id']:v for v in send([block,chore])}
                self.assertEqual(res['f'],block)
                self.assertEqual(res['x'],chore)
                with self.assertRaises(urllib.error.HTTPError): send([dict(block,end=80)])
                with self.assertRaises(urllib.error.HTTPError): send([dict(task,id='../bad')])
            finally:
                srv.shutdown()
                srv.server_close()

if __name__=='__main__': unittest.main()
