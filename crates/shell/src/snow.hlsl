Texture2D photo : register(t0);
SamplerState linearClamp : register(s0);
cbuffer Frame : register(b0) { float t; float2 viewport; float pad; float4 bend; float4 tuft; float4 joints[6]; }

float4 vs(uint id : SV_VertexID) : SV_Position {
    return float4(id == 2 ? 3 : -1, id == 1 ? 3 : -1, 0, 1);
}
float bell(float2 d) { return exp2(-dot(d,d)); }
float mask(float2 p, float2 center, float2 size) {
    float2 d=(p-center)/size;
    return 1-smoothstep(.28,1,dot(d,d));
}
float3 hash(float2 p) {
    float3 v=frac(p.xyx*float3(.1031,.1030,.0973));
    v+=dot(v,v.yzx+33.33);
    return frac((v.xxy+v.yzz)*v.zyx);
}
// Depth controls velocity, defocus and apparent flake radius.
float flakes(float2 p, float z, float spacing, float wind) {
    float2 grid=(p-float2(wind,54*t)*z)/spacing+z*43;
    float3 r=hash(floor(grid));
    float2 d=(frac(grid)-.23-.54*r.xy)*spacing;
    d.x+=spacing*.105*sin(t*(1+r.z)+r.y*31);
    d.x+=.32*d.y;
    d.y*=.74;
    float radius=(.5+.86*r.z)*z;
    float blur=.36+abs(z-1.3)*.76;
    return (.25+.75*r.z)*(1-smoothstep(max(0,radius-blur),radius+blur,length(d)))/max(1,blur);
}
float gust(float s) {
    return .64*sin(1.95*s)+.31*sin(3.63*s+.4)+.13*sin(5.2*s);
}
float3 sampleAt(float2 p) { return photo.SampleLevel(linearClamp,p/float2(1280,720),0).rgb; }
float3 eyelid(float3 col,float2 q,float2 axis,float2 size,float closed) {
    float2 d=float2(dot(q,axis),dot(q,float2(-axis.y,axis.x)))/size;
    float edge=1-smoothstep(.78,1.05,abs(d.x));
    float arc=.66*(1-d.x*d.x);
    float lid=lerp(-1.2,arc,closed);
    float shade=edge*smoothstep(-1.3,-.7,d.y)*(1-smoothstep(lid,lid+.18,d.y));
    col=lerp(col,float3(.61,.50,.52)+.05*d.y,shade*closed);
    float lash=edge*(1-smoothstep(.08,.23,abs(d.y-lid)));
    return lerp(col,float3(.085,.052,.077),lash*closed)+float3(.14,.32,.27)*bell((d+.2)*6)*(1-closed)*(.68+.32*sin(3*t));
}
// Matte in scene coordinates. Keep the dark glass, blue snow and collar
// visible through gaps between strands, even inside the wind envelope.
float hairAlpha(float2 p, float3 rgb) {
    float warm = rgb.r - rgb.b;
    if (p.y < 90) {
        float limit = 14 + 1.14*max(0,p.x-360);
        float radius = length((p-float2(344,50))/float2(54,47));
        return smoothstep(.76,.92,radius)*(1-smoothstep(limit,limit+3,p.y))*smoothstep(.035,.16,rgb.r);
    }
    if (p.x > 376) {
        float gold = smoothstep(-.012,.018,warm)*smoothstep(.045,.12,rgb.r);
        float rim = smoothstep(.46,.84,rgb.r)*smoothstep(-.045,.005,warm);
        float aboveCoat = 1-smoothstep(205,214,p.y);
        float outsideCoat = smoothstep(397,403,p.x-.25*p.y);
        return max(gold, rim*max(aboveCoat,outsideCoat))*smoothstep(.04,.12,rgb.r);
    }
    float lock = smoothstep(-.045,-.005,warm)*smoothstep(.055,.13,rgb.r);
    return lock*(1-smoothstep(316,320,p.y));
}

// Only composite moving hair over the stationary photograph. Extend nearby
// background colours into the narrow areas uncovered by each moving lock.
float3 hairOver(float2 p, float2 q, float3 base) {
    float3 moving = sampleAt(q);
    float alpha = hairAlpha(q,moving);
    float uncovered = hairAlpha(p,base)*(1-alpha);
    if (uncovered > .001) {
        float2 behind = p + normalize(q-p)*5;
        float3 fill = sampleAt(behind);
        float3 dark = p.x<376 && p.y>90 ? float3(.045,.06,.092) : float3(.015,.019,.026);
        fill = lerp(fill,dark,max(hairAlpha(behind,fill),smoothstep(.15,.38,fill.b)));
        base = lerp(base,fill,hairAlpha(p,base));
    }
    return lerp(base,moving,alpha);
}

// Tapered loose strands. The control points bow before the ends catch up.
float strand(float2 p, float y0, float y1, float4 xs) {
    float u=saturate((p.y-y0)/(y1-y0));
    float v=1-u;
    float x=dot(xs,float4(v*v*v,3*v*v*u,3*v*u*u,u*u*u));
    float slope=3*dot(xs.yzw-xs.xyz,float3(v*v,2*v*u,u*u))/(y1-y0);
    float d=abs(p.x-x)*rsqrt(1+slope*slope);
    return smoothstep(0,.18,u)*(1-smoothstep(.73,1,u))*(1-smoothstep(.03,.49-.16*u,d));
}

// Interpolate the integrated offsets along each painted curl.
float2 curl(float u, float4 first, float4 last) {
    float4 w=saturate(u-float4(0,1,2,3));
    return w.x*first.xy+w.y*(first.zw-first.xy)
          +w.z*(last.xy-first.zw)+w.w*(last.zw-last.xy);
}
float4 ps(float4 position:SV_Position):SV_Target {
    float2 p=(position.xy-.5*viewport)/max(viewport.x/1280,viewport.y/720)+float2(640,360);
    float3 col=sampleAt(p);

    if(p.x<515 && p.x>236 && p.y<335) {
        float2 q=p;
        // Let the envelope extend past the free ends, including their travel.
        float left=mask(p,float2(327,292),float2(66,71))
                   *smoothstep(236,316,p.y)*smoothstep(269,300,p.x);
        float wisp=smoothstep(331,357,p.x)*(1-smoothstep(286,300,p.y));
        left*=1-smoothstep(359,374,p.x-1.6*min(0,p.y-280));
        left*=1-smoothstep(322,334,p.y);
        float right=mask(p,float2(473,212),float2(51,64))
                   *smoothstep(155,234,p.y)*smoothstep(428,454,p.x);
        right*=smoothstep(0,26,p.x-425-.75*(p.y-191));
        right*=1-smoothstep(239,253,p.y);
        float c=mask(p,float2(379,26),float2(76,52))*smoothstep(347,389,p.x);
        float l=lerp(bend.x,bend.y,smoothstep(263,314,p.y));
        float r=lerp(bend.z,bend.w,smoothstep(178,230,p.y));
        // Curved ends swing across the lock, lifting slightly at full deflection.
        // Split the fan along the painted locks, keeping a shared attachment.
        float inner=1-smoothstep(310,331,p.x-.36*(p.y-290));
        float tail=smoothstep(282,312,p.y);
        float follow=lerp(l,tuft.y,inner*tail);
        float2 drift=float2(-6.2*follow,1.6*follow+.85*follow*follow);
        drift.x*=1-.37*tail;
        float2 flick=float2(-2.6*tuft.x,5.6*tuft.x+1.8*tuft.w);
        if (left>0) {
            float2 mainTip=curl((p.y-286)/7,joints[0],joints[1]);
            float2 loose=curl((p.y-276)/8,joints[4],joints[5]);
            float2 curled=curl((p.x-333)/6,joints[2],joints[3]);
            float2 offset=lerp(mainTip,loose,inner);
            drift+=float2(-offset.x,offset.y);
            flick+=float2(curled.y,curled.x);
            q+=left*lerp(drift,flick,wisp);
        }
        q+=right*float2(-7.2*r,2.7*r+1.1*r*r);

        q.x-=c*5*gust(t-.004*p.x);
        q.y+=c*4*sin(2.4*t)*smoothstep(0,23,p.y);
        float travel=length(q-p);
        if (travel>.001) col=lerp(col,hairOver(p,q,col),smoothstep(0,.65,travel));
        if (p.x>258 && p.x<372 && p.y>219 && p.y<326) {
            float outer=strand(p,229,299-3*tuft.w,
                float4(269,272+3*bend.x,282+6*tuft.x,314+10*tuft.w));
            float lower=strand(p,266,314-2*tuft.y,
                float4(296,308+2*bend.x,331+7*bend.y,312+7*tuft.y+joints[5].z));
            float fine=strand(p,272,322-3*tuft.z,
                float4(310,321+2*bend.x,348+8*bend.y,324+7*tuft.z+joints[1].z));
            col=lerp(col,float3(.64,.55,.49),.53*outer+.42*lower+.50*fine);
        }
    }

    float cycle=fmod(t,11.7);
    float blink=1-smoothstep(.018,.137,min(abs(cycle-3.3),abs(cycle-8.45)));
    if(p.x<400 && p.y<215) {
        col=eyelid(col,p-float2(303,195),float2(.97,-.24),float2(16,10),blink);
        col=eyelid(col,p-float2(371,171),float2(.81,-.586),float2(10,12),blink);
    }
    if(p.x>354 && p.x<523 && p.y<290) {
        float age=frac(t*.258);
        float fog=0;
        [unroll] for(int i=0;i<5;i++){
            float u=saturate(age*1.6-i*.105);
            float2 center=float2(357+107*u,232-33*u*u+6*sin(7*u+i));
            fog+=bell((p-center)/float2(5+25*u,2+17*u))*sin(3.14159*u)*(1-u);
        }
        col+=float3(.063,.081,.097)*fog*smoothstep(355,378,p.x);
    }
    float2 light=p-float2(966,512);
    float2 farLight=p-float2(1210,265);
    float cone=bell(float2(light.x-80,light.y-.44*light.x)/float2(97,36))+
               bell(float2(farLight.x-56,farLight.y-.46*farLight.x)/float2(67,24));
    col+=float3(.04,.11,.16)*cone*(.56+.2*sin(2*t)+.24*sin(.91*t));
    float2 hood=p-float2(730,414);
    col+=float3(.088,.067,.047)*bell(float2(hood.x-79*sin(.83*t),hood.y-.54*hood.x)/float2(49,11));
    float wind=-23*t+12*sin(.96*t)+4*sin(2*t);
    float snow=.37*flakes(p,.63,47,wind)+.61*flakes(p,1.23,83,wind)+
               .74*flakes(p,2.1,138,wind)+.72*flakes(p,4.6,257,wind);
    snow*=1-.93*mask(p,float2(327,192),float2(132,105));
    return float4(lerp(col,float3(.79,.9,1),saturate(snow*(1+cone*2))),1);
}
// Winter armor. Snow sweeps down and right along the streaks in the source.
// Coordinates are in the uncropped 1440 x 810 illustration.
float spindrift(float2 p, float z, float pitch, float wind, float soft) {
    float2 grid=(p-z*float2(wind,53*t))/pitch+z*67.3;
    float3 seed=hash(floor(grid));
    float2 d=(frac(grid)-.24-.52*seed.xy)*pitch;
    float phase=seed.z*19+t*(1.1+seed.x);
    d+=pitch*float2(.09*sin(phase),.04*cos(phase*.76));
    float2 axis=normalize(float2(.97+.31*sin(phase*.61),1));
    d=float2(dot(d,axis),dot(d,axis.yx*float2(-1,1)));
    d.x*=.41+.29*seed.y;
    float radius=z*(.4+1.1*seed.z)*(.9+.24*cos(phase*2));
    return (.33+.67*seed.z)*(1-smoothstep(max(0,radius-soft),radius+soft,length(d)));
}

float4 winter(float4 position:SV_Position):SV_Target {
    float2 size=float2(1440,810);
    float2 p=(position.xy-.5*viewport)/max(viewport.x/size.x,viewport.y/size.y)+size*.5;
    float3 col=photo.SampleLevel(linearClamp,p/size,0).rgb;
    float wind=61*t+14*sin(.87*t)+4*sin(1.97*t);
    float gusts=.5+.32*sin(.87*t+1.57)+.18*sin(1.97*t+1.57);
    float face=mask(p,float2(885,162),float2(155,161));
    float trees=1-smoothstep(344,485,p.x);
    float sky=1-smoothstep(85,158,p.y);
    float distanceFade=max(trees,sky)*(1-face);
    float shine=dot(col,float3(.25,.62,.13));
    float bank=.5+.5*sin(.006*p.x-.004*p.y-.47*t+.8*sin(.23*t));
    col*=1+(.14*bank-.07)*smoothstep(.12,.84,shine)*(1-face);
    // A sliding reflection, restricted to the existing sunlit edge of the barrel.
    float2 edge=float2(p.x,p.y-99-.223*p.x);
    float sheen=bell(float2((p.x-226-184*sin(.62*t))/66,edge.y/9));
    col+=float3(.14,.16,.19)*sheen*smoothstep(.24,.82,shine);
    float2 lamp=p-float2(306,612);
    col+=float3(.11,.14,.17)*bell(float2(lamp.x-26*sin(.75*t),lamp.y+.32*lamp.x)/float2(10,24))
         *mask(lamp,0,float2(54,51))*(.45+.4*sin(.75*t));
    // Wind lifts loose powder from the two snow-covered turret ridges.
    if (p.y<208 && p.x>548) {
        float powder=0;
        [unroll] for(int i=0;i<12;i++){
            float3 h=hash(float2(i,37));
            float u=frac(t*(.33+.16*h.y)+h.x);
            float x=i<6 ? 569+180*h.z : 1026+218*h.z;
            float y=i<6 ? 193-.21*(x-569) : 98+.0012*(x-1130)*(x-1130);
            float2 center=float2(x+u*(53+45*h.y),y-(14+22*h.x)*sin(2.3*u));
            powder+=bell((p-center)/float2(9+26*u,2+8*u))*u*(1-u)*4;
        }
        col=lerp(col,float3(.84,.91,1),saturate(.14*powder*gusts)*(1-face));
    }
    float fine=.48*spindrift(p,.85,41,wind,.63)+.38*spindrift(p,1.46,74,wind,.98);
    float nearSnow=.34*spindrift(p,2.75,147,wind,2.1)+.24*spindrift(p,5.1,259,wind,5.8);
    float distant=.38*spindrift(p,.56,29,wind,.81)*distanceFade;
    float alpha=(fine+nearSnow+distant)*(1-.94*face)*(.77+.36*gusts);
    return float4(lerp(col,float3(.86,.93,1),saturate(alpha)),1);
}
