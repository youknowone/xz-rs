#include <lzma.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
static double now(void){struct timespec t;clock_gettime(CLOCK_PROCESS_CPUTIME_ID,&t);return t.tv_sec+t.tv_nsec*1e-9;}
int main(int c,char**v){ // bench enc|dec preset mf reps file
 int preset=atoi(v[2]); int reps=atoi(v[4]);
 FILE*f=fopen(v[5],"rb");fseek(f,0,2);size_t n=ftell(f);rewind(f);
 uint8_t*in=malloc(n);if(fread(in,1,n,f)!=n)return 1;
 lzma_options_lzma o;lzma_lzma_preset(&o,preset);
 if(strcmp(v[3],"-")){ if(!strcmp(v[3],"hc3"))o.mf=LZMA_MF_HC3; if(!strcmp(v[3],"hc4"))o.mf=LZMA_MF_HC4; if(!strcmp(v[3],"bt2"))o.mf=LZMA_MF_BT2; if(!strcmp(v[3],"bt3"))o.mf=LZMA_MF_BT3; if(!strcmp(v[3],"bt4"))o.mf=LZMA_MF_BT4;}
 lzma_filter fl[]={{LZMA_FILTER_LZMA2,&o},{LZMA_VLI_UNKNOWN,NULL}};
 size_t cap=lzma_stream_buffer_bound(n);uint8_t*out=malloc(cap);size_t op=0;uint8_t*back=malloc(n);
 double best=1e9; int dec=!strcmp(v[1],"dec");
 for(int i=0;i<(dec?1:reps);i++){op=0;double t=now();
  lzma_ret r=lzma_stream_buffer_encode(fl,LZMA_CHECK_CRC32,NULL,in,n,out,&op,cap); if(r){printf("enc %d\n",r);return 1;}
  t=now()-t;if(t<best)best=t;}
 if(dec){best=1e9;for(int i=0;i<reps;i++){uint64_t ml=UINT64_MAX;size_t ip=0,bp=0;double t=now();
  lzma_ret r=lzma_stream_buffer_decode(&ml,LZMA_IGNORE_CHECK,NULL,out,&ip,op,back,&bp,n);if(r||bp!=n||memcmp(back,in,n)){printf("dec %d\n",r);return 1;}
  t=now()-t;if(t<best)best=t;}}
 uint32_t h=lzma_crc32(out,op,0);
 printf("%s p%d %s size=%zu crc=%08x best=%.4f s %.1f MB/s\n",v[1],preset,v[3],op,h,best,n/best/1e6);
}
