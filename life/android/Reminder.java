package ray.smooth.life;
import android.app.*;
import android.content.*;
import org.json.*;
public class Reminder extends BroadcastReceiver {
    static void show(Context c,JSONObject t){
        String id=t.optString("id");
        NotificationManager nm=c.getSystemService(NotificationManager.class);
        nm.createNotificationChannel(new NotificationChannel("reminders","生活提醒",NotificationManager.IMPORTANCE_HIGH));
        if(!nm.areNotificationsEnabled())return;
        Notification.Builder b=new Notification.Builder(c,"reminders").setSmallIcon(R.drawable.mark)
            .setContentTitle(t.optString("title")).setContentText("到时间了 · 处理后点完成")
            .setCategory(Notification.CATEGORY_REMINDER).setOnlyAlertOnce(true)
            .setContentIntent(PendingIntent.getActivity(c,0,new Intent(c,Main.class),PendingIntent.FLAG_IMMUTABLE))
            .addAction(new Notification.Action.Builder(null,"完成",Store.action(c,id,"done")).build())
            .addAction(new Notification.Action.Builder(null,"延后 15 分钟",Store.action(c,id,"later")).build());
        nm.notify(id,1,b.build());
    }
    public void onReceive(Context c,Intent i){
        if(i.getData()==null){Store.restore(c);return;}
        String id=i.getData().getLastPathSegment();
        try{
            if("ring".equals(i.getAction())){
                JSONObject t=new JSONObject(Store.prefs(c).getString("row:"+id,"{}"));
                if(!t.optBoolean("done"))Store.schedule(c,t);
                return;
            }
            Store.update(c,id,"done".equals(i.getAction()));
            PendingResult pending=goAsync();
            Store.worker.execute(()->{try{Store.sync(c);}finally{pending.finish();}});
        }catch(Exception ignored){}
    }
}
