"""Local-only editor for Smooth. No network or credentials required."""
from datetime import datetime as DT, timedelta
from pathlib import Path
import uuid, json, time, sys, os
import tkinter as tk
from tkinter import ttk, messagebox

def stamp(d):
    return int(d.timestamp()*1000)
def moment(day,clock):
    return stamp(DT.strptime(day+' '+clock,'%Y-%m-%d %H:%M'))
def rows(folder):
    allrows={}
    for p in folder.glob('*.json'):
        t=json.loads(p.read_bytes())
        old=allrows.get(t['id'])
        if not old or (t['done'],t['rev'],t['by'])>(old['done'],old['rev'],old['by']):
            allrows[t['id']]=t
    return allrows

def edit(folder,kind,key):
    folder.mkdir(exist_ok=True,parents=True)
    old=rows(folder).get(key,{})
    if key and (not old or old['done']):return
    focus=kind=='focus'
    root=tk.Tk()
    root.title('Smooth Life')
    root.configure(bg='#191925',padx=24,pady=18)
    root.option_add('*Font','{Microsoft YaHei UI} 11')
    def label(text):
        tk.Label(root,text=text,bg='#191925',fg='#d6d2eb',anchor='w').pack(fill='x',pady=(9,4))
    def field(name,value,options=None):
        label(name)
        v=tk.StringVar(value=value)
        if options:
            box=ttk.Combobox(root,textvariable=v,values=options,width=38,state='readonly')
        else:box=ttk.Entry(root,textvariable=v,width=40)
        box.pack(fill='x',ipady=4)
        return v
    tk.Label(root,text='专注时段' if focus else '记录琐事',bg='#191925',fg='white',font=('Microsoft YaHei UI',18,'bold')).pack(anchor='w')
    name=field('名称',old.get('title',''))
    now=DT.now()
    if focus:
        a=DT.fromtimestamp(old['start']/1000) if old else (now+timedelta(minutes=15)).replace(second=0,microsecond=0)
        b=DT.fromtimestamp(old['end']/1000) if old else a+timedelta(hours=1)
        day=field('日期  YYYY-MM-DD',str(a.date()))
        start=field('开始  HH:MM',a.strftime('%H:%M'))
        end=field('结束  HH:MM',b.strftime('%H:%M'))
        label('本时段待办 · 每行一项，勾选状态随名称保留')
        notes=tk.Text(root,height=6,width=38,wrap='word')
        notes.pack(fill='x')
        notes.insert('1.0','\n'.join(i['text'] for i in old.get('items',[])))
    else:
        mins=field('预计分钟 · 外出请含往返',str(old.get('minutes',10)))
        place=field('场景',old.get('place','室内'),['室内','外出'])
        if not old:
            def suggest(*_):
                for word,n,where in [('理发',60,'外出'),('取快递',15,'外出'),('晾衣服',10,'室内'),('倒垃圾',5,'外出')]:
                    if word in name.get():
                        mins.set(str(n))
                        place.set(where)
                        break
            name.trace_add('write',suggest)
        delay=field('几分钟后提醒 · 空白不新增提醒','')
        if old.get('due'):label('已有提醒 '+DT.fromtimestamp(old['due']/1000).strftime('%m/%d %H:%M')+' · 填 0 取消')
        before=field('截止条件','指定日期首段专注前' if old.get('before') else '不限',['不限','今天首段专注前','明天首段专注前','指定日期首段专注前'])
        date=field('指定日期  YYYY-MM-DD',old.get('before') or str(now.date()+timedelta(days=1)))
    def save(remove=False):
        try:
            latest=rows(folder)
            if key and latest.get(key)!=old:raise ValueError('记录已更新，请重新打开。')
            t=dict(old,id=key or str(uuid.uuid4()),by='pc',title=name.get().strip(),done=remove,
                   rev=max(int(time.time()*1000),old.get('rev',0)+1),due=old.get('due',0),kind=kind)
            if not 0<len(t['title'])<=100:raise ValueError('请输入 1 到 100 字的名称')
            if focus and not remove:
                s,e=moment(day.get(),start.get()),moment(day.get(),end.get())
                if e<=s:raise ValueError('结束时间必须晚于开始时间，请分天标注。')
                if any(x.get('kind')=='focus' and not x['done'] and x['id']!=key and x['start']<e and x['end']>s for x in latest.values()):
                    raise ValueError('与已有专注时段重叠，请调整时间')
                prev={i['text']:i['checked'] for i in old.get('items',[])}
                lines=list(dict.fromkeys(i.strip() for i in notes.get('1.0','end').splitlines() if i.strip()))
                if len(lines)>40 or any(len(i)>100 for i in lines):raise ValueError('最多 40 项，每项 100 字')
                t.update(start=s,end=e,items=[dict(text=i,checked=prev.get(i,False)) for i in lines])
            elif not remove:
                n=int(mins.get())
                if not 1<=n<=1440:raise ValueError('请填写 1 到 1440 分钟')
                if delay.get().strip():
                    m=int(delay.get())
                    if not 0<=m<=525600:raise ValueError('请检查提醒时间')
                    t['due']=int(time.time()*1000)+m*60000 if m else 0
                d={'不限':'','今天首段专注前':str(DT.now().date()),'明天首段专注前':str(DT.now().date()+timedelta(days=1))}.get(before.get(),date.get())
                if d:d=str(DT.strptime(d,'%Y-%m-%d').date())
                t.update(minutes=n,place=place.get(),before=d)
            path=folder/(t['id']+'.pc.json')
            tmp=path.with_suffix('.'+uuid.uuid4().hex+'.tmp')
            tmp.write_text(json.dumps(t),encoding='utf8')
            os.replace(tmp,path)
            root.destroy()
        except (ValueError,OSError) as exc:messagebox.showerror('未保存',str(exc),parent=root)
    tk.Button(root,text='保存',command=save,bg='#c7bafa',relief='flat').pack(fill='x',pady=(18,4),ipady=4)
    if key:tk.Button(root,text='移除此项',command=lambda:save(True) if messagebox.askyesno('移除','确定移除此项？') else None).pack(fill='x')
    root.after(100,root.lift)
    root.mainloop()
if __name__=='__main__':edit(Path(sys.argv[1]),sys.argv[2],sys.argv[3] if len(sys.argv)>3 else '')
