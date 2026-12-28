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
    EditText input(LinearLayout row,String hint,float weight){
        EditText t=new EditText(this);t.setHint(hint);t.setTextSize(16);t.setSingleLine(true);
        row.addView(t,new LinearLayout.LayoutParams(0,px(56),weight));return t;
    }
    static final String INK="#F6F6FA", DIM="#B1B2C0", ACC="#C6BEFF";
    ScrollView scroll;
    TextView focusTab,lifeTab,day;
    boolean focusMode,history,manualSync;
    final Set<String> expanded=new HashSet<>();
    GradientDrawable glass(int radius,int top,int bottom){
        GradientDrawable g=new GradientDrawable(GradientDrawable.Orientation.TL_BR,new int[]{top,bottom});
        g.setCornerRadius(px(radius));g.setStroke(1,0x38FFFFFF);return g;
    }
    TextView text(LinearLayout root,String s,int size,String color,int pad){
        TextView t=new TextView(this);t.setText(s);t.setTextSize(size);t.setTextColor(Color.parseColor(color));
        t.setPadding(0,px(pad),0,px(pad));t.setGravity(Gravity.CENTER_VERTICAL);
        t.setIncludeFontPadding(false);root.addView(t,new LinearLayout.LayoutParams(-1,-2));return t;
    }
    void flex(View t){t.setLayoutParams(new LinearLayout.LayoutParams(0,-2,1));}
    void gap(LinearLayout box,int n){box.addView(new Space(this),new LinearLayout.LayoutParams(-1,px(n)));}
    void rule(LinearLayout box){View v=new View(this);v.setBackgroundColor(0x24FFFFFF);box.addView(v,new LinearLayout.LayoutParams(-1,1));}
    void click(View v,Runnable f){
        v.setOnClickListener(x->f.run());v.setFocusable(true);
        v.setForeground(new android.graphics.drawable.RippleDrawable(android.content.res.ColorStateList.valueOf(0x24FFFFFF),null,bg("#FFFFFF")));
    }
    LinearLayout line(LinearLayout root){
        LinearLayout r=new LinearLayout(this);r.setGravity(Gravity.CENTER_VERTICAL);root.addView(r,new LinearLayout.LayoutParams(-1,-2));return r;
    }
    TextView action(LinearLayout r,String s,String desc,Runnable f){
        TextView a=text(r,s,20,DIM,0);a.setGravity(Gravity.CENTER);a.setContentDescription(desc);
        a.setLayoutParams(new LinearLayout.LayoutParams(px(48),px(48)));click(a,f);return a;
    }
    void menu(String title,String[] names,Runnable... actions){
        Dialog d=new Dialog(this,android.R.style.Theme_Material_Dialog_NoActionBar);
        LinearLayout box=new LinearLayout(this);box.setOrientation(1);box.setPadding(px(24),px(14),px(24),px(24));
        box.setBackground(glass(28,0xff292935,0xff14141d));
        text(box,title,14,DIM,12);
        for(int i=0;i<names.length;i++){
            rule(box);int k=i;TextView item=text(box,names[i],17,names[i].startsWith("移除")?"#FFADAF":INK,16);
            item.setMinHeight(px(54));click(item,()->{d.dismiss();actions[k].run();});
        }
        ScrollView pane=new ScrollView(this);pane.addView(box);
        d.setContentView(pane);d.setCanceledOnTouchOutside(true);
        Window w=d.getWindow();w.setBackgroundDrawable(new android.graphics.drawable.ColorDrawable(Color.TRANSPARENT));
        w.setGravity(Gravity.BOTTOM);w.setDimAmount(.48f);d.show();
        w.setLayout(Math.min(px(510),getResources().getDisplayMetrics().widthPixels-px(22)),-2);
    }
    void addMenu(){
        menu("随手记",new String[]{"专注时段","生活琐事","洗衣服  ·  50 分钟后提醒","取快递  ·  15 分钟","理发  ·  60 分钟"},
            ()->edit(true,null),()->edit(false,null),()->add("晾衣服",50),()->add("取快递",0),()->add("理发",0));
    }
    void connection(){
        menu(state.getText().toString(),new String[]{"立即同步","导入电脑配对文件","通知与提醒"},
            ()->{toast("正在同步");manualSync=true;sync();},()->startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE),7),
            ()->{if(!Store.exact(this))permissions();else startActivity(new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE,getPackageName()));});
    }
    TextView tab(LinearLayout dock,String title,boolean selected){
        TextView t=text(dock,title,16,INK,0);t.setLayoutParams(new LinearLayout.LayoutParams(0,px(48),1));t.setGravity(Gravity.CENTER);
        click(t,()->switchTo(selected));return t;
    }
    void paintTab(TextView t,boolean on){
        t.setSelected(on);t.setTextColor(Color.parseColor(on?INK:DIM));
        t.setBackground(on?glass(26,0x39ffffff,0x17ffffff):null);
    }
    public void onCreate(Bundle b){
        super.onCreate(b);
        Window win=getWindow();win.setStatusBarColor(Color.TRANSPARENT);win.setNavigationBarColor(Color.TRANSPARENT);
        win.getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_LAYOUT_STABLE|View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN|View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
        LinearLayout page=new LinearLayout(this);page.setOrientation(1);
        page.setBackground(new android.graphics.drawable.Drawable(){
            final Paint paint=new Paint(Paint.ANTI_ALIAS_FLAG);
            public void draw(Canvas canvas){
                float w=getBounds().width(),h=getBounds().height();if(w<=0||h<=0)return;
                canvas.drawColor(0xff090a10);
                paint.setShader(new RadialGradient(w*.96f,h*.04f,w*.98f,0xff302b4d,0x00302b4d,Shader.TileMode.CLAMP));
                canvas.drawRect(0,0,w,h,paint);
                paint.setShader(new RadialGradient(0,h*.48f,w*.85f,0x92304655,0x00304655,Shader.TileMode.CLAMP));canvas.drawRect(0,0,w,h,paint);
            }
            public void setAlpha(int a){} public void setColorFilter(ColorFilter c){} public int getOpacity(){return PixelFormat.OPAQUE;}
        });
        page.setOnApplyWindowInsetsListener((v,i)->{v.setPadding(i.getSystemWindowInsetLeft(),i.getSystemWindowInsetTop(),i.getSystemWindowInsetRight(),i.getSystemWindowInsetBottom());return i;});
        setContentView(page);
        scroll=new ScrollView(this);scroll.setVerticalScrollBarEnabled(false);
        page.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));
        body=new LinearLayout(this);body.setOrientation(1);body.setPadding(px(22),px(12),px(22),px(20));
        scroll.addView(body);
        LinearLayout header=line(body);
        day=text(header,"",15,DIM,0);flex(day);
        state=new TextView(this);state.setText("本地记录");
        TextView more=action(header,"•••","同步与设置",this::connection);more.setTextSize(14);more.setLetterSpacing(.08f);
        permission=text(body,"",13,"#FFCE90",8);click(permission,this::permissions);
        focusMode=Store.prefs(this).getBoolean("focus",true);
        tasks=group(body,true);
        LinearLayout bottom=line(page);bottom.setGravity(Gravity.CENTER);bottom.setPadding(px(20),px(8),px(20),px(18));
        LinearLayout dock=line(bottom);
        dock.setLayoutParams(new LinearLayout.LayoutParams(0,-2,1));dock.setBackground(glass(32,0x24ffffff,0x0cffffff));
        dock.setPadding(px(5),px(5),px(5),px(5));
        focusTab=tab(dock,"专注",true);lifeTab=tab(dock,"琐事",false);
        bottom.addView(new Space(this),new LinearLayout.LayoutParams(px(14),1));
        TextView plus=action(bottom,"＋","新建时段或记录琐事",this::addMenu);
        plus.setLayoutParams(new LinearLayout.LayoutParams(px(58),px(58)));plus.setTextSize(26);plus.setTextColor(0xff161323);
        plus.setBackground(glass(30,0xffe4dfff,0xffafa1f9));
        if(Build.VERSION.SDK_INT>=33&&checkSelfPermission("android.permission.POST_NOTIFICATIONS")!=0)
            requestPermissions(new String[]{"android.permission.POST_NOTIFICATIONS"},1);
    }
    void permissions(){
        try{
        if(!getSystemService(NotificationManager.class).areNotificationsEnabled())
            startActivity(new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE,getPackageName()));
        else if(!Store.exact(this))startActivity(new Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM,Uri.parse("package:"+getPackageName())));
        }catch(ActivityNotFoundException e){toast("请在系统设置里开启通知与精确闹钟");}
    }
    void toast(String msg){Toast.makeText(this,msg,Toast.LENGTH_SHORT).show();}
    protected void onActivityResult(int req,int result,Intent data){
        super.onActivityResult(req,result,data);
        if(req==7&&result==RESULT_OK&&data!=null)try{
            String raw=Store.read(getContentResolver().openInputStream(data.getData()),4096);
            String url=new JSONObject(raw).getString("url");
            new AlertDialog.Builder(this).setTitle("连接你的电脑？").setMessage(url+"\n仅导入自己电脑生成的文件。配对后将同步本机事项。")
                .setNegativeButton("取消",null).setPositiveButton("连接",(d,w)->{
                    try{Store.pair(this,raw);manualSync=true;sync();}catch(Exception e){toast("配对文件无效");}
                }).show();
        }catch(Exception e){toast("无法读取配对文件");}
    }
    protected void onResume(){super.onResume();Store.restore(this);draw();timer.post(refresh);}
    protected void onPause(){timer.removeCallbacks(refresh);super.onPause();}
    void sync(){
        if(working.getAndSet(true))return;
        Store.worker.execute(()->{
            String msg=Store.sync(getApplicationContext());working.set(false);
            runOnUiThread(()->{if(!isDestroyed()){state.setText(msg);if(manualSync){toast(msg);manualSync=false;}draw();}});
        });
    }
    void add(String s,int n){
        try{Store.add(this,s,n);toast("已记录 · "+s);draw();sync();}catch(Exception e){toast("保存失败");}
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
    void switchTo(boolean focus){
        if(focusMode==focus){scroll.smoothScrollTo(0,0);return;}
        focusMode=focus;scroll.scrollTo(0,0);
        tasks.animate().cancel();
        tasks.setAlpha(.4f);tasks.setTranslationY(px(7));
        tasks.animate().alpha(1f).translationY(0).setDuration(190).start();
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
        dialog.getWindow().setBackgroundDrawable(glass(26,0xff282833,0xff14141D));
        dialog.show();
        dialog.getButton(-1).setTextColor(Color.parseColor(ACC));
        dialog.getButton(-2).setTextColor(Color.parseColor(DIM));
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
                if(write(t)){dialog.dismiss();if(fresh && focus!=focusMode)toast(focus?"已加入专注":"已加入琐事");}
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
    LinearLayout pane(){
        LinearLayout p=group(tasks,true);
        p.setBackground(glass(25,0x19FFFFFF,0x07FFFFFF));p.setPadding(px(17),px(10),px(17),px(10));return p;
    }
    void heading(String s){gap(tasks,14);text(tasks,s,14,DIM,6);}
    void hero(String over,String big,String sub,float fraction){
        gap(tasks,22);
        text(tasks,over,15,ACC,2);
        TextView h=text(tasks,big,52,INK,7);
        h.setTypeface(Typeface.create("sans-serif-light",Typeface.NORMAL));h.setLetterSpacing(-.035f);
        h.setSingleLine(true);h.setAutoSizeTextTypeUniformWithConfiguration(22,54,1,android.util.TypedValue.COMPLEX_UNIT_SP);
        h.setHeight(px(82));
        text(tasks,sub,15,DIM,3);
        gap(tasks,22);
        View track=new View(this){
            final Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);
            protected void onDraw(Canvas c){
                int count=Math.max(15,getWidth()/px(6));
                p.setStrokeWidth(px(2));p.setStrokeCap(Paint.Cap.ROUND);
                for(int j=0;j<=count;j++){
                    float x=px(2)+(getWidth()-px(4))*j/(float)count;
                    float height=j%5==0?px(8):px(4);
                    p.setColor(j<=count*fraction?0xffc4baff:0x36ffffff);
                    c.drawLine(x,px(12)-height,x,px(12)+height,p);
                }
            }
        };
        tasks.addView(track,new LinearLayout.LayoutParams(-1,px(24)));gap(tasks,15);
    }
    void empty(String title,String hint,Runnable f){
        LinearLayout box=pane();gap(box,12);
        text(box,title,19,INK,5);text(box,hint,14,DIM,6);
        gap(box,10);click(box,f);
    }
    void focusMenu(JSONObject f){
        menu(f.optString("title"),new String[]{"编辑时段和待办","移除时段"},()->edit(true,f),
            ()->new AlertDialog.Builder(this).setMessage("移除时段及其中的待办？").setNegativeButton("取消",null)
            .setPositiveButton("移除",(d,w)->update(f.optString("id"),true)).show());
    }
    void focusCard(JSONObject f,boolean lead){
        String id=f.optString("id");
        LinearLayout card=pane(),r=line(card);
        LinearLayout body=new LinearLayout(this);body.setOrientation(1);r.addView(body);flex(body);
        text(body,f.optString("title"),lead?21:17,INK,6);
        if(!lead)text(body,Plan.when(f.optLong("start"))+"  –  "+Plan.when(f.optLong("end")),13,DIM,4);
        click(body,()->{if(lead)edit(true,f);else{if(!expanded.add(id))expanded.remove(id);draw();}});
        action(r,"⋯","编辑或移除时段",()->focusMenu(f));
        if(!lead&&!expanded.contains(id))return;
        JSONArray items=f.optJSONArray("items");
        if(items==null||items.length()==0){
            TextView t=text(card,"＋ 添加本时段待办",14,ACC,13);click(t,()->edit(true,f));return;
        }
        gap(card,8);
        for(int i=0;i<items.length();i++){
            JSONObject item=items.optJSONObject(i);if(item==null)continue;
            rule(card);boolean done=item.optBoolean("checked");
            LinearLayout row=line(card);row.setMinimumHeight(px(56));
            TextView mark=text(row,done?"✓":"○",21,done?ACC:DIM,0);
            mark.setLayoutParams(new LinearLayout.LayoutParams(px(33),-2));
            TextView name=text(row,item.optString("text"),16,done?DIM:INK,12);flex(name);
            if(done)name.setPaintFlags(name.getPaintFlags()|Paint.STRIKE_THRU_TEXT_FLAG);
            row.setContentDescription((done?"已完成，":"待办，")+item.optString("text"));
            click(row,()->{try{item.put("checked",!done);if(!write(f))draw();}catch(Exception ex){toast("更新失败");}});
        }
    }
    void chore(LinearLayout box,Plan.Job j,long now){
        JSONObject t=j.row;String id=t.optString("id");
        if(box.getChildCount()>0)rule(box);
        LinearLayout r=line(box);r.setMinimumHeight(px(79));
        TextView ok=action(r,"○","完成 "+t.optString("title"),()->update(id,true));
        ok.setTextSize(23);ok.setGravity(Gravity.CENTER_VERTICAL|Gravity.START);
        ok.setLayoutParams(new LinearLayout.LayoutParams(px(37),px(56)));
        LinearLayout middle=new LinearLayout(this);middle.setOrientation(1);middle.setPadding(0,px(10),0,px(10));
        r.addView(middle);flex(middle);
        text(middle,t.optString("title"),17,INK,3);
        String sub=j.limit==0?"尚未标注当天专注":j.at==0?"时间不足":j.at<=now?"现在可做":"建议 "+Plan.when(j.at);
        if(j.limit>0&&j.limit<Long.MAX_VALUE)sub+="  ·  "+Plan.when(j.limit)+" 前";
        text(middle,sub,13,j.at==0?"#F3BC9A":DIM,3);
        click(middle,()->edit(false,t));
        TextView minutes=text(r,Plan.length(t)+" 分",13,ACC,12);
        minutes.setLayoutParams(new LinearLayout.LayoutParams(-2,-2));
        if(t.optLong("due")>0){
            action(r,"⋯","提醒选项",()->menu(t.optString("title"),new String[]{"延后 15 分钟","编辑琐事"},()->update(id,false),()->edit(false,t)));
        }
    }
    void display(List<JSONObject> all){
        paintTab(focusTab,focusMode);paintTab(lifeTab,!focusMode);
        long now=Store.now();
        java.time.LocalDateTime local=Plan.local(now);
        day.setText(local.format(java.time.format.DateTimeFormatter.ofPattern("M 月 d 日    EEEE",Locale.CHINA)));
        String clock=local.format(java.time.format.DateTimeFormatter.ofPattern("HH:mm"));
        float elapsed=(local.getHour()*60+local.getMinute())/1440f;
        all.sort(Comparator.comparingLong(t->t.optLong("start")));
        List<JSONObject> ahead=new ArrayList<>(),past=new ArrayList<>();
        for(JSONObject f:all)if(Plan.focus(f)){
            if(f.optLong("end")<=now)past.add(f);else ahead.add(f);
        }
        JSONObject next=ahead.isEmpty()?null:ahead.get(0);
        long start=next==null?0:next.optLong("start"),end=next==null?0:next.optLong("end");
        if(focusMode){
            if(next==null){
                hero("专注",clock,"接下来，时间由你安排",elapsed);
                empty("＋  留一段专注时间","选好起止时间，写下这段时间想做的事。",()->edit(true,null));
            }else{
                boolean active=start<=now;
                long mins=((active?end:start)-now+59999)/60000;
                hero(active?"专注中 · 剩余":"下一段专注",active?mins+" 分钟":Plan.when(start),
                    active?Plan.when(start)+"   —   "+Plan.when(end):"至 "+Plan.when(end)+"   ·   共 "+((end-start)/60000)+" 分钟",
                    active?(now-start)/(float)Math.max(1,end-start):elapsed);
                focusCard(next,true);
                if(ahead.size()>1)heading("接下来");
                for(int i=1;i<ahead.size();i++)focusCard(ahead.get(i),false);
            }
            if(!past.isEmpty()){
                TextView toggle=text(tasks,(history?"收起":"已结束")+"    "+past.size()+"  段",14,DIM,17);
                click(toggle,()->{history=!history;draw();});
                if(history)for(int i=past.size()-1;i>=0;i--)focusCard(past.get(i),false);
            }
        }else{
            if(next==null)hero("琐事",clock,"没有后续专注时段，自由安排",elapsed);
            else if(start<=now)hero("当前专注至",Plan.when(end),"琐事安排在这段时间之后",(now-start)/(float)Math.max(1,end-start));
            else hero("可用时间",(start-now)/60000+" 分钟","下一段专注   "+Plan.when(start),elapsed);
            List<Plan.Job> jobs=Plan.assign(all,now);
            int previous=-1;LinearLayout box=null;
            for(Plan.Job j:jobs){
                int section=j.at==0?0:j.at<=now?1:2;
                if(previous!=section){heading(section==0?"需要调整":section==1?"现在适合做":"稍后再做");box=pane();previous=section;}
                chore(box,j,now);
            }
            if(jobs.isEmpty())empty("暂时没有琐事","想起什么，点一下就能记下来。",this::addMenu);
        }
    }
}
