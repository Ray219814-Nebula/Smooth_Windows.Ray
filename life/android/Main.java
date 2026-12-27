package ray.smooth.life;

import android.app.*;
import android.os.*;
import android.content.*;
import android.net.Uri;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.widget.*;
import android.view.*;
import android.provider.Settings;
import org.json.*;
import java.util.*;
import java.util.concurrent.atomic.AtomicBoolean;

public class Main extends Activity {
    LinearLayout body,tasks;
    TextView state,permission;

    Handler timer=new Handler(Looper.getMainLooper());
    AtomicBoolean working=new AtomicBoolean();
    final Runnable refresh=new Runnable(){public void run(){sync();timer.postDelayed(this,15000);}};
    int px(int n){return Math.round(n*getResources().getDisplayMetrics().density);}
    GradientDrawable bg(String color){
        GradientDrawable d=new GradientDrawable();d.setColor(Color.parseColor(color));d.setCornerRadius(px(17));return d;
    }
    TextView label(LinearLayout root,String value,int size,String color){
        TextView t=new TextView(this);t.setText(value);t.setTextSize(size);t.setTextColor(Color.parseColor(color));
        t.setPadding(px(6),px(7),px(6),px(7));root.addView(t);return t;
    }
    LinearLayout group(LinearLayout root,boolean vertical){
        LinearLayout r=new LinearLayout(this);r.setOrientation(vertical?1:0);
        LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.setMargins(0,px(6),0,px(6));root.addView(r,p);return r;
    }
    void button(LinearLayout row,String s,boolean primary,Runnable f){
        Button b=new Button(this);b.setText(s);b.setTextSize(14);b.setAllCaps(false);
        b.setPadding(px(3),0,px(3),0);b.setTextColor(Color.parseColor(primary?"#16132C":"#F3EFFF"));
        b.setBackground(bg(primary?"#BEB2FF":"#343249"));
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,px(48),1);lp.setMargins(px(3),0,px(3),0);
        row.addView(b,lp);b.setOnClickListener(v->f.run());
    }
    EditText input(LinearLayout row,String hint,float weight){
        EditText t=new EditText(this);t.setHint(hint);t.setTextSize(16);t.setSingleLine(true);
        row.addView(t,new LinearLayout.LayoutParams(0,px(56),weight));return t;
    }
    public void onCreate(Bundle b){
        super.onCreate(b);
        ScrollView scroll=new ScrollView(this);scroll.setBackgroundColor(Color.parseColor("#11101D"));
        body=new LinearLayout(this);body.setOrientation(1);body.setPadding(px(16),px(42),px(16),px(52));
        scroll.addView(body);setContentView(scroll);
        label(body,"SMOOTH   /   LIFE",12,"#BEB2FF");
        label(body,"生活",34,"#FFFFFF").setTypeface(Typeface.DEFAULT_BOLD);
        state=label(body,"本地记录",13,"#B9B6CA");
        permission=label(body,"",14,"#FFCE90");permission.setOnClickListener(v->permissions());
        focusMode=Store.prefs(this).getBoolean("focus",true);
        LinearLayout tabs=group(body,false);
        button(tabs,"专注",false,()->switchTo(true));button(tabs,"琐事",false,()->switchTo(false));
        focusTab=(Button)tabs.getChildAt(0);lifeTab=(Button)tabs.getChildAt(1);
        LinearLayout create=group(body,false);
        button(create,"＋ 专注时段",true,()->edit(true,null));button(create,"＋ 记琐事",true,()->edit(false,null));
        LinearLayout fast=group(body,false);
        button(fast,"洗衣 50 分",false,()->add("晾衣服",50));
        button(fast,"取快递",false,()->add("取快递",0));
        button(fast,"理发 60 分",false,()->add("理发",0));
        tasks=group(body,true);
        LinearLayout tools=group(body,false);
        button(tools,"导入电脑配对文件",false,()->startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT)
            .setType("*/*").addCategory(Intent.CATEGORY_OPENABLE),7));
        button(tools,"立即同步",false,this::sync);
        label(body,"同一 Wi-Fi 下同步。后台同步可能延迟，定时提醒由手机本地触发。",12,"#AAA7BC");
        if(Build.VERSION.SDK_INT>=33&&checkSelfPermission("android.permission.POST_NOTIFICATIONS")!=0)
            requestPermissions(new String[]{"android.permission.POST_NOTIFICATIONS"},1);
    }
    void permissions(){
        if(!getSystemService(NotificationManager.class).areNotificationsEnabled())
            startActivity(new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE,getPackageName()));
        else if(!Store.exact(this))startActivity(new Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM,Uri.parse("package:"+getPackageName())));
    }
    void toast(String msg){Toast.makeText(this,msg,Toast.LENGTH_SHORT).show();}
    protected void onActivityResult(int req,int result,Intent data){
        super.onActivityResult(req,result,data);
        if(req==7&&result==RESULT_OK&&data!=null)try{
            String raw=Store.read(getContentResolver().openInputStream(data.getData()),4096);
            String url=new JSONObject(raw).getString("url");
            new AlertDialog.Builder(this).setTitle("连接你的电脑？").setMessage(url+"\n仅导入自己电脑生成的文件。配对后将同步本机事项。")
                .setNegativeButton("取消",null).setPositiveButton("连接",(d,w)->{
                    try{Store.pair(this,raw);sync();}catch(Exception e){toast("配对文件无效");}
                }).show();
        }catch(Exception e){toast("无法读取配对文件");}
    }
    protected void onResume(){super.onResume();Store.restore(this);draw();timer.post(refresh);}
    protected void onPause(){timer.removeCallbacks(refresh);super.onPause();}
    void sync(){
        if(working.getAndSet(true))return;
        Store.worker.execute(()->{
            String msg=Store.sync(getApplicationContext());working.set(false);
            runOnUiThread(()->{if(!isDestroyed()){state.setText(msg);draw();}});
        });
    }
    void add(String s,int n){
        try{Store.add(this,s,n);draw();sync();}catch(Exception e){toast("保存失败");}
    }
    void update(String id,boolean done){
        try{Store.update(this,id,done);draw();sync();}catch(Exception e){toast("更新失败");}
    }
    void draw(){
        String warn=!getSystemService(NotificationManager.class).areNotificationsEnabled()?"通知未开启 · 点此设置":
            !Store.exact(this)?"提醒可能延迟 · 点此允许精确闹钟":"";
        permission.setText(warn);permission.setVisibility(warn.isEmpty()?8:0);
        tasks.removeAllViews();
        List<JSONObject> all=Store.rows(this);
        all.removeIf(t->t.optBoolean("done"));
        display(all);
    }
    boolean focusMode;
    Button focusTab,lifeTab;
    void switchTo(boolean focus){
        focusMode=focus;
        Store.prefs(this).edit().putBoolean("focus",focus).apply();
        draw();
    }
    EditText field(LinearLayout root,String label,String val){
        label(root,label,13,"#C6C1DE");
        EditText t=input(group(root,false),label,1);
        t.setText(val);return t;
    }
    void edit(boolean focus,JSONObject src){
        boolean fresh=src==null;
        JSONObject old=fresh?new JSONObject():src;
        ScrollView scroll=new ScrollView(this);
        LinearLayout root=new LinearLayout(this);
        root.setOrientation(1);root.setPadding(px(18),0,px(18),0);scroll.addView(root);
        EditText name=field(root,"名称",old.optString("title",""));
        long a=old.optLong("start",Store.now()+900000);
        EditText date=null,start=null,end=null,notes=null,duration=null,delay=null;
        android.widget.Spinner before=new android.widget.Spinner(this);
        CheckBox outside=new CheckBox(this);
        if(focus){
            date=field(root,"日期",Plan.local(a).toLocalDate().toString());
            start=field(root,"开始 HH:mm",Plan.local(a).toLocalTime().toString().substring(0,5));
            end=field(root,"结束 HH:mm",Plan.local(old.optLong("end",a+3600000)).toLocalTime().toString().substring(0,5));
            JSONArray prev=old.optJSONArray("items");StringBuilder lines=new StringBuilder();
            if(prev!=null)for(int i=0;i<prev.length();i++)lines.append(prev.optJSONObject(i).optString("text")).append("\n");
            label(root,"时段待办 · 每行一项",13,"#C6C1DE");
            notes=new EditText(this);notes.setSingleLine(false);notes.setMinLines(3);notes.setText(lines.toString().trim());root.addView(notes);
        }else{
            duration=field(root,"预计分钟（含往返）",String.valueOf(Plan.length(old)));
            duration.setInputType(2);
            outside.setText("外出");outside.setChecked(old.optString("place").equals("外出"));root.addView(outside);
            delay=field(root,old.optLong("due")>0?"提醒 "+Plan.when(old.optLong("due"))+" · 空白保留，0 取消":"几分钟后提醒 · 可留空","");
            delay.setInputType(2);
            label(root,"完成期限",13,"#C6C1DE");
            List<String> choices=new ArrayList<>(Arrays.asList("不限","今天第一次专注前","明天第一次专注前"));
            if(!old.optString("before").isEmpty())choices.add(old.optString("before")+" 首段专注前");
            before.setAdapter(new ArrayAdapter<>(this,android.R.layout.simple_spinner_dropdown_item,choices));
            root.addView(before);if(choices.size()>3)before.setSelection(3);
        }
        final EditText d=date,s=start,e=end,n=notes,len=duration,wait=delay;
        AlertDialog dialog=new AlertDialog.Builder(this).setTitle(focus?"专注时段":"生活琐事").setView(scroll)
            .setNegativeButton("取消",null).setPositiveButton("保存",null).create();
        dialog.show();
        dialog.getButton(-1).setOnClickListener(v->{
            try{
                String title=name.getText().toString().trim();
                if(title.isEmpty()||title.length()>100)throw new Exception();
                JSONObject t=new JSONObject(old.toString()).put("kind",focus?"focus":"chore").put("title",title)
                    .put("id",fresh?UUID.randomUUID().toString():old.optString("id")).put("done",false).put("due",old.optLong("due"));
                if(focus){
                    long x=Plan.parse(d.getText().toString(),s.getText().toString());
                    long y=Plan.parse(d.getText().toString(),e.getText().toString());
                    if(y<=x){toast("结束时间需晚于开始时间");return;}
                    for(JSONObject f:Store.rows(this))if(Plan.focus(f)&&!f.optBoolean("done")&&!f.optString("id").equals(t.optString("id"))
                        &&x<f.optLong("end")&&f.optLong("start")<y){toast("与已有专注时段重叠");return;}
                    JSONArray items=new JSONArray(),prev=old.optJSONArray("items");
                    Set<String> seen=new HashSet<>();
                    for(String line:n.getText().toString().split("\n")){
                        String text=line.trim();if(text.isEmpty()||!seen.add(text))continue;
                        if(items.length()>=40||text.length()>100)throw new Exception();
                        boolean done=false;
                        if(prev!=null)for(int k=0;k<prev.length();k++)if(text.equals(prev.optJSONObject(k).optString("text")))done=prev.optJSONObject(k).optBoolean("checked");
                        items.put(new JSONObject().put("text",text).put("checked",done));
                    }
                    t.put("items",items).put("start",x).put("end",y);
                }else{
                    int size=Integer.parseInt(len.getText().toString());
                    if(size<1||size>1440)throw new Exception();
                    if(wait.length()>0){
                        int m=Integer.parseInt(wait.getText().toString());
                        if(m<0||m>525600)throw new Exception();
                        t.put("due",m==0?0:Store.now()+m*60000L);
                    }
                    int choice=before.getSelectedItemPosition();
                    t.put("minutes",size).put("place",outside.isChecked()?"外出":"室内")
                        .put("before",choice==0?"":choice==3?old.optString("before"):java.time.LocalDate.now().plusDays(choice-1).toString());
                }
                if(write(t))dialog.dismiss();
            }catch(Exception ex){toast("请检查名称、时间格式和分钟数");}
        });
    }
    boolean write(JSONObject t){
        try{
            String raw=Store.prefs(this).getString("row:"+t.getString("id"),null);
            if(raw!=null&&new JSONObject(raw).optLong("rev")!=t.optLong("rev")){toast("已同步新版本，请重新编辑");return false;}
            Store.save(this,t.put("by","phone").put("rev",Math.max(Store.now(),t.optLong("rev")+1)));
            draw();sync();return true;
        }catch(Exception ex){toast("保存失败");return false;}
    }
    LinearLayout card(String name,String subtitle){
        LinearLayout card=group(tasks,true);card.setBackground(bg("#201F31"));card.setPadding(px(10),px(8),px(10),px(12));
        label(card,name,19,"#FFFFFF");label(card,subtitle,14,"#BEB2FF");return card;
    }
    void display(List<JSONObject> all){
        focusTab.setText(focusMode?"● 专注":"专注");lifeTab.setText(focusMode?"琐事":"● 琐事");
        long now=Store.now();
        all.sort(Comparator.comparingLong(t->t.optLong("start")));
        if(focusMode){
            boolean shown=false;
            for(JSONObject f:all)if(Plan.focus(f)){
                shown=true;
                LinearLayout c=card(f.optString("title"),Plan.when(f.optLong("start"))+" — "+Plan.when(f.optLong("end"))+(f.optLong("end")<=now?" · 已结束":""));
                JSONArray arr=f.optJSONArray("items");
                for(int k=0;k<arr.length();k++){
                    JSONObject item=arr.optJSONObject(k);
                    CheckBox cb=new CheckBox(this);cb.setText(item.optString("text"));cb.setChecked(item.optBoolean("checked"));c.addView(cb);
                    cb.setOnClickListener(v->{try{item.put("checked",cb.isChecked());write(f);}catch(Exception ex){toast("更新失败");}});
                }
                LinearLayout r=group(c,false);button(r,"编辑",false,()->edit(true,f));
                button(r,"移除时段",false,()->new AlertDialog.Builder(this).setMessage("移除时段及其中的待办？").setNegativeButton("取消",null)
                    .setPositiveButton("移除",(d,w)->update(f.optString("id"),true)).show());
            }
            if(!shown)label(tasks,"先标出一段想保护的时间。",15,"#CBC5EA");
        }else{
            String status="没有后续专注时段 · 自由安排";
            for(JSONObject f:all)if(Plan.focus(f)&&f.optLong("end")>now){
                status=f.optLong("start")<=now?"专注时段内 · "+Plan.when(f.optLong("end"))+" 结束":
                    "距离下次专注还有 "+((f.optLong("start")-now)/60000)+" 分钟";break;
            }
            label(tasks,status,15,"#CBC5EA");
            for(Plan.Job j:Plan.assign(all,now)){
                JSONObject t=j.row;String id=t.optString("id");
                String sub=j.limit==0?"请先标注当天专注时段":j.at==0?"时间不足":j.at<=now?"现在可做":"建议 "+Plan.when(j.at);
                sub+=" · "+Plan.length(t)+" 分钟";
                if(j.limit>0&&j.limit<Long.MAX_VALUE)sub+=" · "+Plan.when(j.limit)+" 前";
                LinearLayout c=card(t.optString("title"),sub);
                LinearLayout r=group(c,false);button(r,"编辑",false,()->edit(false,t));
                if(t.optLong("due")>0)button(r,"延后15分",false,()->update(id,false));
                button(r,"完成",true,()->update(id,true));
            }
        }
    }
}
