#!/usr/bin/env python3
"""Where does the time of one person go among busy agents? Milliseconds, the middle of 15.

  waits.py PROGRAM...
"""
import asyncio
import multiprocessing
import statistics
import sys
import time

import routes
import speed
def press(port,keys,n,cheap,stop,res):
    async def main():
        took=[]
        async def one(i):
            l=speed.Line(port,keys[i%4],f'a{i}')
            while not stop.is_set():
                b=time.monotonic(); await l.ask(*(("GET","/v1/me") if cheap else routes.search("word17","word99")),None); took.append((time.monotonic()-b)*1000)
        await asyncio.gather(*map(one,range(n))); res.put((len(took),statistics.median(took)))
    asyncio.run(main())
if __name__=='__main__':
    for b in sys.argv[1:]:
        s=routes.Server(b); v=1
        try:
            for k in range(0,5000,500): s.ask(*routes.saved([routes.page(i) for i in range(k,k+500)]))
            s.stop(); keys=[s.new_key(f'agents/a{i}','work') for i in range(4)]; s.start()
            for w in (routes.search("word17","word99"),routes.TABLE): s.ask(*w)
            print(b[-7:],'agents  me  open  open_after_save  save | agents: answers/s, their ms | server cores')
            for n,cheap in ((0,0),(4,0),(8,0),(16,0),(32,0),(64,0),(64,1)):
                stop,res=multiprocessing.Event(),multiprocessing.Queue(); p=None
                if n: p=multiprocessing.Process(target=press,args=(s.port,keys,n,cheap,stop,res)); p.start(); time.sleep(1)
                b0,c0=time.monotonic(),s.processor(); me,op,af,sa=[],[],[],[]
                for _ in range(15):
                    me.append(s.ask("GET","/v1/me")[1]); op.append(s.ask(*routes.opened(9))[1])
                    sa.append(s.ask(*routes.saved([routes.page(3,v)]))[1]); v+=1
                    af.append(s.ask(*routes.opened(9))[1])
                span,cores=time.monotonic()-b0,s.processor()-c0; stop.set()
                m=(0,0)
                if p: m=res.get(timeout=60); p.join()
                f=lambda x: f'{statistics.median(x):8.1f}'
                print(f'{n:3}','cheap ' if cheap else 'search',f(me),f(op),f(af),f(sa),f'| {m[0]/(span+1):7.0f} {m[1]:7.1f} | {cores/1000/span:5.1f}',flush=True)
        finally: s.close()
