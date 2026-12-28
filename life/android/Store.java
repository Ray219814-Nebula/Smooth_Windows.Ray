package ray.smooth.life;

import android.content.*;
import android.app.*;
import android.app.job.*;
import android.net.Uri;
import android.os.Build;
import java.util.*;
import java.util.concurrent.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.net.URL;
import java.security.*;
import java.security.cert.*;
import javax.net.ssl.*;
import org.json.*;

final class Store {
    static final ExecutorService worker=Executors.newSingleThreadExecutor();
    static long now(){return System.currentTimeMillis();}
    static SharedPreferences prefs(Context c){return c.getSharedPreferences("life",0);}
    static synchronized List<JSONObject> rows(Context c){
        List<JSONObject> out=new ArrayList<>();
        for(Map.Entry<String,?> e:prefs(c).getAll().entrySet()){
            if(e.getKey().startsWith("row:"))try{out.add(new JSONObject((String)e.getValue()));}
            catch(JSONException ignored){}
        }
        return out;
    }
    static boolean wins(JSONObject t,JSONObject o){
        if(o==null)return true;
        if(t.optBoolean("done")!=o.optBoolean("done"))return t.optBoolean("done");
        long a=t.optLong("rev"),b=o.optLong("rev");
        return a>b || (a==b && t.optString("by").compareTo(o.optString("by"))>0);
    }
    static synchronized void save(Context c,JSONObject t)throws Exception{
        String id=t.getString("id"),key="row:"+id;
        String prev=prefs(c).getString(key,null);
        if(!wins(t,prev==null?null:new JSONObject(prev)))return;
        if(!prefs(c).edit().putString(key,t.toString()).commit())throw new IOException();
        schedule(c,t);
        if(Plan.focus(t))for(JSONObject j:rows(c))if(!j.optBoolean("done")&&!j.optString("before").isEmpty())schedule(c,j);
    }
    static void add(Context c,String title,int minutes)throws Exception{
        long n=now();
        save(c,new JSONObject().put("id",UUID.randomUUID().toString()).put("title",title)
             .put("rev",n).put("due",minutes==0?0:n+minutes*60000L).put("done",false).put("by","phone"));
    }
    static synchronized void update(Context c,String id,boolean done)throws Exception{
        JSONObject t=new JSONObject(prefs(c).getString("row:"+id,"{}"));
        if(!id.equals(t.optString("id"))||t.optBoolean("done"))return;
        t.put("done",done).put("by","phone").put("rev",Math.max(now(),t.optLong("rev")+1));
        if(!done)t.put("due",now()+900000);
        save(c,t);
    }
    static PendingIntent action(Context c,String id,String op){
        Intent i=new Intent(c,Reminder.class).setAction(op).setData(Uri.parse("life://task/"+id));
        return PendingIntent.getBroadcast(c,0,i,PendingIntent.FLAG_IMMUTABLE|PendingIntent.FLAG_UPDATE_CURRENT);
    }
    static boolean exact(Context c){
        return Build.VERSION.SDK_INT<31||c.getSystemService(AlarmManager.class).canScheduleExactAlarms();
    }
    static void schedule(Context c,JSONObject t){
        String id=t.optString("id");
        AlarmManager a=c.getSystemService(AlarmManager.class);
        PendingIntent p=action(c,id,"ring");
        a.cancel(p);
        long due=t.optLong("due");
        // Only derive a deadline reminder when no explicit time was selected.
        if(due==0 && !t.optString("before").isEmpty()){
            long limit=Plan.limit(t,rows(c));
            if(limit>0 && limit<Long.MAX_VALUE){
                long last=limit-Plan.length(t)*Plan.M;
                due=last;
            }
        }
        if(t.optBoolean("done")||due==0||due>now())c.getSystemService(NotificationManager.class).cancel(id,1);
        if(t.optBoolean("done")||due==0)return;
        if(due<=now()){Reminder.show(c,t);return;}
        if(exact(c))try{a.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP,due,p);return;}catch(SecurityException ignored){}
        a.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP,due,p);
    }
    static void restore(Context c){
        for(JSONObject t:rows(c))if(!t.optBoolean("done"))schedule(c,t);
        // A rejected periodic job must not prevent opening the local planner.
        try{
            JobScheduler js=c.getSystemService(JobScheduler.class);
            if(js!=null && js.getPendingJob(71)==null){
                int result=js.schedule(new JobInfo.Builder(71,new ComponentName(c,SyncJob.class))
                    .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY).setPersisted(true).setPeriodic(900000).build());
                if(result!=JobScheduler.RESULT_SUCCESS)android.util.Log.w("SmoothLife","Periodic sync unavailable");
            }
        }catch(SecurityException | IllegalStateException | IllegalArgumentException ex){
            android.util.Log.w("SmoothLife","Periodic sync unavailable; foreground sync remains active",ex);
        }
    }
    static String read(InputStream in,int max)throws IOException{
        try(InputStream stream=in;ByteArrayOutputStream out=new ByteArrayOutputStream()){
            byte[] b=new byte[4096];int n;
            while((n=stream.read(b))!=-1){if(out.size()+n>max)throw new IOException();out.write(b,0,n);}
            return out.toString("UTF-8");
        }
    }
    static void pair(Context c,String data)throws Exception{
        JSONObject p=new JSONObject(data);
        if(!p.getString("url").matches("https://[0-9.]+:48631/v1/sync")||!p.getString("pin").matches("[0-9a-f]{64}")
           ||!p.getString("token").matches("[a-zA-Z0-9_-]{43}"))throw new IOException();
        prefs(c).edit().putString("pair",p.toString()).apply();
    }
    static String sync(Context c){
        String raw=prefs(c).getString("pair",null);
        if(raw==null)return "保存在手机 · 可导入配对文件";
        HttpsURLConnection h=null;
        try{
            JSONObject cfg=new JSONObject(raw);
            final String pin=cfg.getString("pin");
            SSLContext tls=SSLContext.getInstance("TLS");
            tls.init(null,new TrustManager[]{new X509TrustManager(){
                public X509Certificate[] getAcceptedIssuers(){return new X509Certificate[0];}
                public void checkClientTrusted(X509Certificate[] cs,String type)throws CertificateException{throw new CertificateException();}
                public void checkServerTrusted(X509Certificate[] cs,String type)throws CertificateException{
                    try{
                        cs[0].checkValidity();
                        byte[] hash=MessageDigest.getInstance("SHA-256").digest(cs[0].getPublicKey().getEncoded());
                        StringBuilder b=new StringBuilder();
                        for(byte v:hash)b.append(String.format(Locale.US,"%02x",v&255));
                        if(!pin.equals(b.toString()))throw new CertificateException();
                    }catch(Exception e){throw new CertificateException(e);}
                }
            }},null);
            h=(HttpsURLConnection)new URL(cfg.getString("url")).openConnection(java.net.Proxy.NO_PROXY);
            h.setSSLSocketFactory(tls.getSocketFactory());
            h.setInstanceFollowRedirects(false);
            h.setConnectTimeout(4000);h.setReadTimeout(5000);h.setDoOutput(true);
            h.setRequestMethod("POST");
            h.setRequestProperty("Authorization","Bearer "+cfg.getString("token"));
            h.setRequestProperty("Content-Type","application/json");
            JSONArray send=new JSONArray();
            for(JSONObject t:rows(c))if("phone".equals(t.optString("by")))send.put(t);
            byte[] bytes=send.toString().getBytes(StandardCharsets.UTF_8);
            h.setFixedLengthStreamingMode(bytes.length);
            try(OutputStream os=h.getOutputStream()){os.write(bytes);}
            int status=h.getResponseCode();
            if(status==403)return "配对凭据不匹配 · 请重新导入电脑配对文件";
            if(status==400)return "电脑未接受任务数据 · 请检查两端版本";
            if(status!=200)return "电脑同步服务返回错误 "+status;
            JSONArray result=new JSONArray(read(h.getInputStream(),4194304));
            for(int i=0;i<result.length();i++)save(c,result.getJSONObject(i));
            return "已同步 · "+android.text.format.DateFormat.format("HH:mm",now());
        }catch(SSLException e){return "电脑证书验证失败 · 请核对系统时间和配对文件";}
        catch(java.net.SocketTimeoutException e){return "连接超时 · 请确认同一 Wi-Fi 允许设备互访";}
        catch(java.net.NoRouteToHostException e){return "无法访问电脑地址 · 请检查局域网连接";}
        catch(java.net.ConnectException e){return "连接失败 · 请检查电脑同步服务和 Wi-Fi";}
        catch(JSONException e){return "同步数据格式异常 · 请检查两端版本";}
        catch(Exception e){return "已保存在手机 · 同步异常 "+e.getClass().getSimpleName();}
        finally{if(h!=null)h.disconnect();}
    }
}
