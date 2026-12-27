package ray.smooth.life;
import android.app.job.*;
public class SyncJob extends JobService {
    public boolean onStartJob(JobParameters p){
        Store.worker.execute(()->{Store.sync(this);jobFinished(p,false);});
        return true;
    }
    public boolean onStopJob(JobParameters p){return true;}
}
