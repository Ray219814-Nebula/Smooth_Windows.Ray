package ray.smooth.life;

import java.time.*;
import java.time.format.DateTimeFormatter;
import java.util.*;
import org.json.*;

final class Plan {
    static final long M=60000L;
    static LocalDateTime local(long ms){return LocalDateTime.ofInstant(Instant.ofEpochMilli(ms),ZoneId.systemDefault());}
    static String when(long ms){
        LocalDateTime d=local(ms);
        return d.format(DateTimeFormatter.ofPattern(d.toLocalDate().equals(LocalDate.now())?"HH:mm":"MM-dd HH:mm"));
    }
    static long parse(String d,String time){
        return LocalDateTime.parse(d+"T"+time).atZone(ZoneId.systemDefault()).toInstant().toEpochMilli();
    }
    static boolean focus(JSONObject t){return "focus".equals(t.optString("kind"));}
    static int length(JSONObject t){
        String title=t.optString("title");
        return t.optInt("minutes",title.equals("理发")?60:title.equals("取快递")?15:10);
    }
    static long limit(JSONObject t,List<JSONObject> all){
        String day=t.optString("before");
        if(day.isEmpty())return Long.MAX_VALUE;
        long best=Long.MAX_VALUE;
        for(JSONObject f:all)if(!f.optBoolean("done")&&focus(f)&&local(f.optLong("start")).toLocalDate().toString().equals(day))
            best=Math.min(best,f.optLong("start"));
        return best==Long.MAX_VALUE?0:best;
    }
    static final class Job {
        JSONObject row;
        long at,limit;
        Job(JSONObject t,List<JSONObject> all){row=t;limit=limit(t,all);}
    }
    static List<Job> assign(List<JSONObject> all,long now){
        List<long[]> busy=new ArrayList<>();
        List<Job> jobs=new ArrayList<>();
        for(JSONObject t:all)if(!t.optBoolean("done")){
            if(focus(t))busy.add(new long[]{t.optLong("start"),t.optLong("end")});
            else jobs.add(new Job(t,all));
        }
        jobs.sort(Comparator.comparingLong((Job j)->j.limit)
            .thenComparingLong(j->j.row.optLong("due")==0?Long.MAX_VALUE:j.row.optLong("due"))
            .thenComparingInt(j->length(j.row)).thenComparing(j->j.row.optString("id")));
        for(Job j:jobs){
            long size=length(j.row)*M;
            long at=Math.max(now,j.row.optLong("due"));
            busy.sort(Comparator.comparingLong(w->w[0]));
            for(long[] w:busy){
                if(at+size<=w[0])break;
                at=Math.max(w[1],at);
            }
            if(at+size<=j.limit){j.at=at;busy.add(new long[]{at,at+size});}
        }
        jobs.sort(Comparator.comparingLong(j->j.at));
        return jobs;
    }
}
