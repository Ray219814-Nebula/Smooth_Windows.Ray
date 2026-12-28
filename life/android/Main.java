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
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.ZoneId;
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
    LinearLayout group(LinearLayout root,boolean vertical){
        LinearLayout r=new LinearLayout(this);r.setOrientation(vertical?1:0);
        LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.setMargins(0,px(6),0,px(6));root.addView(r,p);return r;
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
    void addMenu(){edit(focusMode,null);}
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
    EditText bare(LinearLayout parent,String hint,String value,int size){
        EditText field=new EditText(this);
        field.setBackground(null);field.setSingleLine(true);field.setHint(hint);field.setText(value);
        field.setTextSize(size);field.setTextColor(Color.WHITE);field.setHintTextColor(0xff90909f);
        field.setPadding(0,px(9),0,px(9));field.setMinHeight(px(50));
        field.setContentDescription(hint);parent.addView(field,new LinearLayout.LayoutParams(-1,-2));return field;
    }
    TextView option(LinearLayout parent,String caption){
        LinearLayout row=line(parent);
        flex(text(row,caption,15,DIM,12));
        TextView value=text(row,"",16,INK,13);
        value.setLayoutParams(new LinearLayout.LayoutParams(-2,-2));
        value.setGravity(Gravity.END|Gravity.CENTER_VERTICAL);value.setMinHeight(px(50));
        return value;
    }
    TextView link(LinearLayout row,String title,Runnable action){
        TextView v=text(row,title,15,ACC,12);v.setMinHeight(px(48));v.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams size=new LinearLayout.LayoutParams(0,px(44),1);
        size.setMargins(px(2),0,px(2),0);v.setLayoutParams(size);
        v.setBackground(glass(24,0x15ffffff,0x09ffffff));v.setTextSize(14);click(v,action);return v;
    }
    // Shared bottom sheet for time, date and destructive confirmations.
    final class Sheet {
        final Dialog dialog=new Dialog(Main.this,android.R.style.Theme_Material_Dialog_NoActionBar);
        final LinearLayout box=new LinearLayout(Main.this);
        Sheet(String title){
            Window w=dialog.getWindow();
            w.setGravity(Gravity.BOTTOM);
            w.setBackgroundDrawable(new android.graphics.drawable.ColorDrawable(Color.TRANSPARENT));
            w.setDimAmount(.42f);
            w.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN);
            box.setOrientation(1);
            box.setPadding(px(22),px(14),px(22),px(22));
            box.setBackground(glass(30,0xff292a3a,0xff12141d));
            LinearLayout top=line(box);
            TextView h=text(top,title,19,INK,9);flex(h);h.setTypeface(Typeface.DEFAULT_BOLD);
            action(top,"×","取消",dialog::dismiss).setTextSize(24);
            gap(box,6);
        }
        void buttons(String left,Runnable alt,String right,boolean danger,Runnable commit){
            gap(box,16);
            LinearLayout row=line(box);
            TextView l=link(row,left,alt),r=link(row,right,commit);
            l.setTextColor(Color.parseColor(INK));
            r.setTextColor(danger?0xffffb5ba:0xff181426);
            r.setTypeface(Typeface.DEFAULT_BOLD);
            r.setBackground(danger?glass(25,0x42fa6175,0x2aff5767):glass(25,0xffded7ff,0xffb6abfa));
            for(TextView v:new TextView[]{l,r}){
                LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(0,px(49),1);
                if(v==l)lp.rightMargin=px(10);
                v.setLayoutParams(lp);
            }
        }
        void show(){
            ScrollView scroll=new ScrollView(Main.this);scroll.setVerticalScrollBarEnabled(false);
            scroll.addView(box);dialog.setContentView(scroll);dialog.show();
            Window w=dialog.getWindow();WindowManager.LayoutParams p=w.getAttributes();
            p.width=Math.min(px(490),getResources().getDisplayMetrics().widthPixels-px(20));
            p.height=-2;p.y=px(10);w.setAttributes(p);
            box.setTranslationY(px(14));box.animate().translationY(0).setDuration(180).start();
        }
    }
    String dateName(LocalDate d){
        LocalDate today=LocalDate.now();
        String prefix=d.equals(today)?"今天  ":d.equals(today.plusDays(1))?"明天  ":"";
        return prefix+d.format(java.time.format.DateTimeFormatter.ofPattern(
            d.getYear()==today.getYear()?"M月d日":"yyyy年M月d日",Locale.CHINA));
    }
    String alarmLabel(long ms){
        if(ms==0)return "不提醒";
        LocalDateTime dt=Plan.local(ms);
        return dateName(dt.toLocalDate())+"  "+dt.format(java.time.format.DateTimeFormatter.ofPattern("HH:mm"));
    }
    void calendar(LocalDate selected,boolean future,java.util.function.Consumer<LocalDate> accept){
        Sheet sheet=new Sheet("选择日期");
        LinearLayout root=sheet.box;
        LocalDate[] month={selected.withDayOfMonth(1)};
        LinearLayout nav=line(root);
        Runnable[] render=new Runnable[1];
        action(nav,"‹","上个月",()->{month[0]=month[0].minusMonths(1);render[0].run();});
        TextView caption=text(nav,"",17,INK,6);flex(caption);caption.setGravity(Gravity.CENTER);
        action(nav,"›","下个月",()->{month[0]=month[0].plusMonths(1);render[0].run();});
        LinearLayout week=line(root);
        for(String day:new String[]{"一","二","三","四","五","六","日"}){
            TextView v=text(week,day,13,DIM,10);flex(v);v.setGravity(Gravity.CENTER);
        }
        LinearLayout days=group(root,true);
        render[0]=()->{
            days.removeAllViews();
            LocalDate m=month[0];
            caption.setText(m.getYear()+" 年 "+m.getMonthValue()+" 月");
            int offset=m.getDayOfWeek().getValue()-1;
            for(int i=0;i<m.lengthOfMonth()+offset;i+=7){
                LinearLayout row=line(days);
                for(int k=0;k<7;k++){
                    int n=i+k-offset+1;
                    TextView cell=text(row,"",15,INK,0);
                    cell.setLayoutParams(new LinearLayout.LayoutParams(0,px(43),1));cell.setGravity(Gravity.CENTER);
                    if(n<1||n>m.lengthOfMonth())continue;
                    LocalDate d=m.withDayOfMonth(n);
                    cell.setText(Integer.toString(n));
                    if(future&&d.isBefore(LocalDate.now())){cell.setAlpha(.28f);continue;}
                    if(d.equals(LocalDate.now()))cell.setTextColor(Color.parseColor(ACC));
                    if(d.equals(selected)){cell.setBackground(glass(24,0xffded7ff,0xffb6abfa));cell.setTextColor(0xff181426);}
                    click(cell,()->{accept.accept(d);sheet.dialog.dismiss();});
                }
            }
        };
        render[0].run();
        sheet.buttons("今天",()->{accept.accept(LocalDate.now());sheet.dialog.dismiss();},
            "明天",false,()->{accept.accept(LocalDate.now().plusDays(1));sheet.dialog.dismiss();});
        sheet.show();
    }
    NumberPicker wheel(LinearLayout row,int value,int max,String unit){
        NumberPicker p=new NumberPicker(this);
        p.setDescendantFocusability(ViewGroup.FOCUS_BLOCK_DESCENDANTS);
        p.setMinValue(0);p.setMaxValue(max);p.setWrapSelectorWheel(true);
        String[] values=new String[max+1];
        for(int i=0;i<=max;i++)values[i]=String.format(Locale.ROOT,"%02d",i);
        p.setDisplayedValues(values);p.setValue(value);
        p.setSelectionDividerHeight(0);p.setTextSize(px(30));p.setTextColor(Color.WHITE);
        p.setContentDescription(unit);
        row.addView(p,new LinearLayout.LayoutParams(0,px(168),1));
        return p;
    }
    void pickTime(String title,LocalDateTime initial,boolean alarm,java.util.function.Consumer<LocalDateTime> accept){
        Sheet sheet=new Sheet(title);
        LocalDate[] day={initial.toLocalDate()};
        if(alarm){
            TextView date=option(sheet.box,"日期");
            date.setTextColor(Color.parseColor(ACC));
            date.setText(dateName(day[0])+"  ›");
            click((View)date.getParent(),()->calendar(day[0],true,d->{day[0]=d;date.setText(dateName(d)+"  ›");}));
        }
        FrameLayout frame=new FrameLayout(this);
        sheet.box.addView(frame,new LinearLayout.LayoutParams(-1,px(168)));
        View stripe=new View(this);stripe.setBackground(glass(18,0x24c3b7ff,0x14c3b7ff));
        frame.addView(stripe,new FrameLayout.LayoutParams(-1,px(56),Gravity.CENTER));
        LinearLayout row=new LinearLayout(this);row.setGravity(Gravity.CENTER);
        frame.addView(row,new FrameLayout.LayoutParams(-1,-1));
        NumberPicker hh=wheel(row,initial.getHour(),23,"小时");
        TextView colon=text(row,":",26,ACC,0);colon.setGravity(Gravity.CENTER);
        colon.setLayoutParams(new LinearLayout.LayoutParams(px(24),-2));
        NumberPicker mm=wheel(row,initial.getMinute(),59,"分钟");
        sheet.buttons(alarm?"不提醒":"取消",()->{if(alarm)accept.accept(null);sheet.dialog.dismiss();},
            "确定",false,()->{
                LocalDateTime chosen=day[0].atTime(hh.getValue(),mm.getValue());
                if(alarm&&chosen.atZone(ZoneId.systemDefault()).toInstant().toEpochMilli()<=Store.now()){
                    toast("这个时间已经过去，请换一个时间或选择明天");return;
                }
                accept.accept(chosen);sheet.dialog.dismiss();
            });
        sheet.show();
    }
    void confirmRemoval(JSONObject f){
        Sheet s=new Sheet("移除专注时段？");
        text(s.box,f.optString("title"),18,INK,5);
        text(s.box,Plan.when(f.optLong("start"))+"  —  "+Plan.when(f.optLong("end")),14,ACC,6);
        int count=f.optJSONArray("items")==null?0:f.optJSONArray("items").length();
        if(count>0)text(s.box,"这个时段里的 "+count+" 项待办也会一起移除。",14,DIM,7);
        s.buttons("取消",s.dialog::dismiss,"移除",true,()->{s.dialog.dismiss();update(f.optString("id"),true);});
        s.show();
    }
    void edit(boolean initial,JSONObject src){
        boolean fresh=src==null;
        JSONObject old=fresh?new JSONObject():src;
        Dialog dialog=new Dialog(this,android.R.style.Theme_Material_Dialog_NoActionBar);
        Window window=dialog.getWindow();
        window.setGravity(Gravity.BOTTOM);
        window.setDimAmount(.38f);
        window.setBackgroundDrawable(new android.graphics.drawable.ColorDrawable(Color.TRANSPARENT));
        window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        dialog.setCanceledOnTouchOutside(false);
        LinearLayout page=new LinearLayout(this);page.setOrientation(1);
        page.setBackground(glass(32,0xfa292a3a,0xfc12141d));
        page.setPadding(px(21),px(16),px(21),px(18));
        LinearLayout top=line(page);
        LinearLayout modes=line(top);
        modes.setLayoutParams(new LinearLayout.LayoutParams(0,-2,1));
        TextView focusChoice=text(modes,"专注",16,INK,0);
        TextView choreChoice=text(modes,"琐事",16,DIM,0);
        for(TextView t:new TextView[]{focusChoice,choreChoice}){
            t.setLayoutParams(new LinearLayout.LayoutParams(px(70),px(46)));
            t.setGravity(Gravity.CENTER);
        }
        TextView close=action(top,"×","取消",dialog::dismiss);
        close.setTextSize(25);
        ScrollView form=new ScrollView(this);form.setVerticalScrollBarEnabled(false);
        page.addView(form,new LinearLayout.LayoutParams(-1,-2,1));
        LinearLayout root=new LinearLayout(this);root.setOrientation(1);form.addView(root);
        gap(root,14);
        EditText name=bare(root,"名称",old.optString("title"),23);
        name.setHintTextColor(0xffc0bfd0);
        name.setTypeface(Typeface.create(Typeface.SANS_SERIF,550,false));
        gap(root,6);
        LinearLayout block=group(root,true),chore=group(root,true);
        final boolean[] selected={initial};
        TextView save=text(page,"保存",16,"#19172a",0);
        save.setGravity(Gravity.CENTER);save.setTypeface(Typeface.DEFAULT_BOLD);
        save.setBackground(glass(28,0xffdfd9ff,0xffb7acfa));
        LinearLayout.LayoutParams saveSize=new LinearLayout.LayoutParams(-1,px(52));
        saveSize.topMargin=px(12);save.setLayoutParams(saveSize);
        Runnable show=()->{
            block.setVisibility(selected[0]?View.VISIBLE:View.GONE);
            chore.setVisibility(selected[0]?View.GONE:View.VISIBLE);
            paintTab(focusChoice,selected[0]);paintTab(choreChoice,!selected[0]);
            name.setHint(selected[0]?"这段时间做什么？":"想记下什么？");
            save.setText(!fresh?"保存修改":selected[0]?"添加专注时段":"记下琐事");
            form.scrollTo(0,0);
        };
        if(fresh){
            click(focusChoice,()->{selected[0]=true;show.run();});
            click(choreChoice,()->{selected[0]=false;show.run();});
        }else{
            (initial?choreChoice:focusChoice).setVisibility(View.GONE);
        }
        show.run();
        java.time.LocalDateTime init=Plan.local(old.optLong("start",Store.now()+900000));
        if(fresh&&init.getHour()==23)init=init.toLocalDate().plusDays(1).atTime(0,0);
        java.time.LocalDate[] date={init.toLocalDate()};
        java.time.LocalTime[] times={init.toLocalTime().withSecond(0).withNano(0),
            fresh?init.plusHours(1).toLocalTime().withSecond(0).withNano(0):Plan.local(old.optLong("end")).toLocalTime().withSecond(0).withNano(0)};
        LinearLayout timeRow=line(block);
        TextView from=text(timeRow,"",32,INK,6);flex(from);
        TextView span=text(timeRow,"",12,ACC,6);
        span.setGravity(Gravity.CENTER);
        span.setLayoutParams(new LinearLayout.LayoutParams(px(76),-2));
        TextView until=text(timeRow,"",32,INK,6);flex(until);
        until.setGravity(Gravity.END|Gravity.CENTER_VERTICAL);
        for(TextView t:new TextView[]{from,until}){
            t.setTypeface(Typeface.create(Typeface.SANS_SERIF,600,false));
            t.setFontFeatureSettings("tnum");t.setSingleLine(true);t.setHeight(px(54));
            t.setAutoSizeTextTypeUniformWithConfiguration(15,32,1,android.util.TypedValue.COMPLEX_UNIT_SP);
        }
        View scale=new View(this){
            final Paint p=new Paint(Paint.ANTI_ALIAS_FLAG);
            @Override protected void onDraw(Canvas c){
                int tickCount=40;
                p.setStrokeCap(Paint.Cap.ROUND);
                for(int i=0;i<=tickCount;i++){
                    float x=px(3)+(getWidth()-px(6))*i/(float)tickCount;
                    boolean end=i==0||i==tickCount;
                    int half=px(end?9:i%5==0?6:3);
                    p.setStrokeWidth(px(end?3:2));p.setColor(end?0xffd0c5ff:i%5==0?0x99c6beff:0x55c6beff);
                    c.drawLine(x,px(11)-half,x,px(11)+half,p);
                }
            }
        };
        block.addView(scale,new LinearLayout.LayoutParams(-1,px(22)));
        gap(block,8);
        TextView dateText=option(block,"日期");
        dateText.setTextColor(Color.parseColor(ACC));
        Runnable dateLabel=()->{
            java.time.LocalDate today=java.time.LocalDate.now();
            String tag=date[0].equals(today)?"今天  ":date[0].equals(today.plusDays(1))?"明天  ":"";
            dateText.setText(tag+date[0].format(java.time.format.DateTimeFormatter.ofPattern(
                date[0].getYear()==today.getYear()?"M月d日":"yyyy年M月d日",Locale.CHINA))+"  ›");
        };
        dateLabel.run();
        click((View)dateText.getParent(),()->calendar(date[0],false,d->{date[0]=d;dateLabel.run();}));
        Runnable clockLabel=()->{
            from.setText(times[0].toString());until.setText(times[1].toString());
            long delta=java.time.Duration.between(times[0],times[1]).toMinutes();
            span.setText(delta>0?delta+" 分钟":"时间有误");
            span.setTextColor(Color.parseColor(delta>0?ACC:"#ffafa9"));
            from.setContentDescription("开始 "+times[0]);until.setContentDescription("结束 "+times[1]);
        };
        clockLabel.run();
        for(int i=0;i<2;i++){
            final int k=i;
            click(i==0?from:until,()->pickTime(k==0?"开始时间":"结束时间",date[0].atTime(times[k]),false,picked->{
                long delta=java.time.Duration.between(times[0],times[1]).toMinutes();
                times[k]=picked.toLocalTime();
                if(k==0&&delta>0&&times[0].plusMinutes(delta).isAfter(times[0]))times[1]=times[0].plusMinutes(delta);
                clockLabel.run();
            }));
        }
        gap(block,4);rule(block);gap(block,6);
        JSONArray older=old.optJSONArray("items");StringBuilder lines=new StringBuilder();
        if(older!=null)for(int k=0;k<older.length();k++)lines.append(older.optJSONObject(k).optString("text")).append("\n");
        EditText n=bare(block,"＋  添加待办，换行继续",lines.toString().trim(),17);
        n.setSingleLine(false);n.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_FLAG_MULTI_LINE);
        n.setGravity(Gravity.TOP);n.setMinLines(1);n.setMinHeight(px(52));n.setHintTextColor(0xffb1b2c0);
        LinearLayout quick=line(chore);
        if(fresh)gap(chore,10);
        else quick.setVisibility(View.GONE);
        LinearLayout duration=line(chore);
        flex(text(duration,"预计用时",15,DIM,10));
        EditText len=bare(duration,"分钟",String.valueOf(Plan.length(old)),17);
        len.setInputType(2);len.setGravity(Gravity.END|Gravity.CENTER_VERTICAL);
        len.setLayoutParams(new LinearLayout.LayoutParams(px(75),-2));
        TextView unit=text(duration," 分钟",15,DIM,10);unit.setLayoutParams(new LinearLayout.LayoutParams(-2,-2));
        rule(chore);
        TextView place=option(chore,"场景");
        place.setText(old.optString("place","室内"));
        click((View)place.getParent(),()->place.setText("室内".contentEquals(place.getText())?"外出":"室内"));
        TextView reminder=option(chore,"提醒");
        long[] alarmAt={old.optLong("due")};
        reminder.setText(alarmLabel(alarmAt[0]));
        click((View)reminder.getParent(),()->{
            LocalDateTime seed=alarmAt[0]>Store.now()?Plan.local(alarmAt[0]):LocalDateTime.now().plusMinutes(10);
            pickTime("提醒时间",seed,true,chosen->{
                alarmAt[0]=chosen==null?0:chosen.atZone(ZoneId.systemDefault()).toInstant().toEpochMilli();
                reminder.setText(alarmLabel(alarmAt[0]));
            });
        });
        TextView deadline=option(chore,"完成期限");
        for(TextView t:new TextView[]{deadline,place,reminder})t.setTextColor(Color.parseColor(ACC));
        List<String> choices=new ArrayList<>(Arrays.asList("不限","今天首次专注前","明天首次专注前"));
        if(!old.optString("before").isEmpty())choices.add(old.optString("before")+" 首次专注前");
        int[] choiceIndex={choices.size()>3?3:0};deadline.setText(choices.get(choiceIndex[0]));
        click((View)deadline.getParent(),()->{
            Runnable[] acts=new Runnable[choices.size()];
            for(int i=0;i<acts.length;i++){int k=i;acts[i]=()->{choiceIndex[0]=k;deadline.setText(choices.get(k));};}
            menu("完成期限",choices.toArray(new String[0]),acts);
        });
        if(fresh){

            link(quick,"洗衣服",()->{name.setText("晾衣服");len.setText("10");place.setText("室内");alarmAt[0]=((Store.now()+59999)/60000+50)*60000L;reminder.setText(alarmLabel(alarmAt[0]));});
            link(quick,"取快递",()->{name.setText("取快递");len.setText("15");place.setText("外出");alarmAt[0]=0;reminder.setText("不提醒");});
            link(quick,"理发",()->{name.setText("理发");len.setText("60");place.setText("外出");alarmAt[0]=0;reminder.setText("不提醒");});
        }
        dialog.setContentView(page);dialog.show();
        WindowManager.LayoutParams attrs=window.getAttributes();
        attrs.width=Math.min(px(490),getResources().getDisplayMetrics().widthPixels-px(20));
        attrs.height=WindowManager.LayoutParams.WRAP_CONTENT;
        attrs.y=px(10);window.setAttributes(attrs);
        page.setTranslationY(px(24));page.setAlpha(.2f);
        page.animate().translationY(0).alpha(1).setDuration(210).start();
        save.setOnClickListener(v->{
            boolean focus=selected[0];
            try{
                String title=name.getText().toString().trim();
                if(title.isEmpty()){name.requestFocus();toast("先写个名称");return;}
                if(title.length()>100){toast("名称最多 100 字");return;}
                JSONObject t=new JSONObject(old.toString()).put("kind",focus?"focus":"chore").put("title",title)
                    .put("id",fresh?UUID.randomUUID().toString():old.optString("id")).put("done",false).put("due",old.optLong("due"));
                if(focus){
                    long x=Plan.parse(date[0].toString(),times[0].toString());
                    long y=Plan.parse(date[0].toString(),times[1].toString());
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
                    if(alarmAt[0]!=old.optLong("due") && alarmAt[0]>0 && alarmAt[0]<=Store.now()){toast("提醒时间已过，请重新选择");return;}
                    t.put("due",alarmAt[0]);
                    int choice=choiceIndex[0];
                    t.put("minutes",size).put("place",place.getText().toString())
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
    void hero(String over,String big,String sub,boolean current,float fraction){
        gap(tasks,32);
        if(!current)text(tasks,over,15,ACC,4).setGravity(Gravity.CENTER);
        TextView h;
        if(current){
            TextClock live=new TextClock(this);
            live.setFormat12Hour("HH:mm");live.setFormat24Hour("HH:mm");
            tasks.addView(live,new LinearLayout.LayoutParams(-1,-2));h=live;
        }else h=text(tasks,big,48,INK,0);
        h.setIncludeFontPadding(false);h.setTextColor(Color.WHITE);
        h.setTypeface(Typeface.create(Typeface.SANS_SERIF,650,false));
        h.setFontFeatureSettings("tnum");h.setGravity(Gravity.CENTER);h.setLetterSpacing(-.028f);
        h.setSingleLine(true);h.setAutoSizeTextTypeUniformWithConfiguration(22,current?78:52,1,android.util.TypedValue.COMPLEX_UNIT_SP);
        h.setHeight(px(current?108:80));
        text(tasks,sub,15,DIM,5).setGravity(Gravity.CENTER);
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
    void empty(String title,Runnable f){
        TextView t=text(tasks,title,15,ACC,16);t.setGravity(Gravity.CENTER);click(t,f);
    }
    void focusMenu(JSONObject f){
        menu(f.optString("title"),new String[]{"编辑时段和待办","移除时段"},()->edit(true,f),
            ()->confirmRemoval(f));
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
        if(t.optLong("due")>0)text(middle,"提醒  "+alarmLabel(t.optLong("due")),13,ACC,2);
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
        float elapsed=(local.getHour()*60+local.getMinute())/1440f;
        day.setText(local.format(java.time.format.DateTimeFormatter.ofPattern("M 月 d 日    EEEE",Locale.CHINA)));
        all.sort(Comparator.comparingLong(t->t.optLong("start")));
        List<JSONObject> ahead=new ArrayList<>(),past=new ArrayList<>();
        for(JSONObject f:all)if(Plan.focus(f)){
            if(f.optLong("end")<=now)past.add(f);else ahead.add(f);
        }
        JSONObject next=ahead.isEmpty()?null:ahead.get(0);
        long start=next==null?0:next.optLong("start"),end=next==null?0:next.optLong("end");
        if(focusMode){
            if(next==null){
                hero("","","接下来，时间由你安排",true,elapsed);
                empty("安排一段专注时间",()->edit(true,null));
            }else{
                boolean active=start<=now;
                long mins=((active?end:start)-now+59999)/60000;
                hero(active?"专注中 · 剩余":"下一段专注",active?mins+" 分钟":Plan.when(start),
                    active?Plan.when(start)+"   —   "+Plan.when(end):"至 "+Plan.when(end)+"   ·   共 "+((end-start)/60000)+" 分钟",
                    false,active?(now-start)/(float)Math.max(1,end-start):elapsed);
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
            if(next==null)hero("","","今天的时间，自由安排",true,elapsed);
            else if(start<=now)hero("当前专注至",Plan.when(end),"琐事安排在这段时间之后",false,(now-start)/(float)Math.max(1,end-start));
            else hero("可用时间",(start-now)/60000+" 分钟","下一段专注   "+Plan.when(start),false,elapsed);
            List<Plan.Job> jobs=Plan.assign(all,now);
            int previous=-1;LinearLayout box=null;
            for(Plan.Job j:jobs){
                int section=j.at==0?0:j.at<=now?1:2;
                if(previous!=section){heading(section==0?"需要调整":section==1?"现在适合做":"稍后再做");box=pane();previous=section;}
                chore(box,j,now);
            }
            if(jobs.isEmpty())empty("随手记一件事",this::addMenu);
        }
    }
}
