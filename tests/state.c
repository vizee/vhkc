typedef unsigned char UCHAR;
typedef unsigned long ULONG;
typedef long NTSTATUS;
enum {STATUS_SUCCESS, STATUS_INVALID_PARAMETER, STATUS_BUFFER_OVERFLOW, FAILED};
typedef struct { UCHAR id, mods, reserved, keys[6]; } REPORT;
typedef struct { REPORT state; } DEVICE;
static int calls, fail;
static NTSTATUS Submit(DEVICE *d, REPORT r) {
    ++calls;
    if (fail) return FAILED;
    d->state=r;
    return STATUS_SUCCESS;
}
static NTSTATUS Clear(DEVICE *d) {
    REPORT r={1};
    return Submit(d,r);
}
#include "../driver/state.h"
__declspec(dllimport) void __stdcall ExitProcess(unsigned int);
#define CHECK(x) if (!(x)) ExitProcess(__LINE__)
void entry(void) {
    DEVICE dev={{1}}, *d=&dev;
    ULONG i;
    CHECK(Change(d,1,3)==STATUS_INVALID_PARAMETER);
    CHECK(Change(d,1,0x74)==STATUS_INVALID_PARAMETER);
    CHECK(Change(d,0,4)==STATUS_INVALID_PARAMETER);
    CHECK(Change(d,3,4)==STATUS_INVALID_PARAMETER);
    for (i=0;i<6;i++) { CHECK(!Change(d,1,(UCHAR)(i+4))); }
    CHECK(Change(d,1,10)==STATUS_BUFFER_OVERFLOW);
    CHECK(!Change(d,1,4) && calls==6);
    CHECK(!Change(d,1,0xe0) && !Change(d,1,0xe7) && d->state.mods==129);
    CHECK(!Change(d,2,0xe0) && d->state.mods==128);
    CHECK(!Change(d,2,4) && !Change(d,2,4) && calls==10);
    fail=1;
    CHECK(Change(d,1,10)==FAILED && !d->state.keys[5]);
    fail=0;
    CHECK(!Change(d,1,10) && d->state.keys[5]==10);
    CHECK(!Change(d,0,0) && !d->state.mods && d->state.id==1);
    for(i=0;i<6;i++) { CHECK(!d->state.keys[i]); }
    ExitProcess(0);
}
