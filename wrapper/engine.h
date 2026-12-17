#include <stdint.h>
typedef struct {
 void *(*create)(const char*);
 void (*destroy)(void*);
 void (*midi)(void*,const uint8_t*,int);
 void (*set)(void*,const char*,const char*);
 int (*get)(void*,const char*,char*,int);
 void (*render)(void*,int16_t*,int);
 void *reserved;
 void (*song)(void*,double,double,int,int);
} mpc_engine_t;
