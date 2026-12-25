#include <ntddk.h>
// Keep Clang read-only WDF type records separate from writable .data.
#define WDF_TYPE_DEFAULT_SECTION_NAME ".rdata$vhkc"
#include <wdf.h>
#include <vhf.h>

static const GUID InterfaceId = {0xde592a8b,0xa362,0x4aa1,{0x8b,0xd4,0x93,0x70,0xac,0x27,0xb3,0x18}};
static UCHAR descriptor[] = {
  5,1,9,6,0xa1,1,0x85,1, // keyboard, report 1
  5,7,0x19,0xe0,0x29,0xe7,0x15,0,0x25,1,0x75,1,0x95,8,0x81,2,
  0x95,1,0x75,8,0x81,3,
  0x95,6,0x75,8,0x15,0,0x26,0x73,0,0x19,0,0x29,0x73,0x81,0,0xc0
};
#define CODE(n) CTL_CODE(FILE_DEVICE_UNKNOWN,0x800+(n),METHOD_BUFFERED,FILE_READ_ACCESS|FILE_WRITE_ACCESS)
#define ABI 1
typedef struct { UCHAR id, mods, reserved, keys[6]; } REPORT;
C_ASSERT(sizeof(REPORT)==9);
typedef struct {
    WDFWAITLOCK lock;
    VHFHANDLE vhf;
    WDFFILEOBJECT owner;
    BOOLEAN online, dirty;
    REPORT state;
} DEVICE;
WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(DEVICE, Context)
typedef struct { BOOLEAN closed; } CLIENT;
WDF_DECLARE_CONTEXT_TYPE_WITH_NAME(CLIENT, Client)
DRIVER_INITIALIZE DriverEntry;
EVT_WDF_DRIVER_DEVICE_ADD Add;
EVT_WDF_DEVICE_PREPARE_HARDWARE Prepare;
EVT_WDF_DEVICE_RELEASE_HARDWARE Release;
EVT_WDF_DEVICE_D0_ENTRY Enter;
EVT_WDF_DEVICE_D0_EXIT Leave;
EVT_WDF_FILE_CLEANUP Cleanup;
EVT_WDF_IO_QUEUE_IO_DEVICE_CONTROL Control;

static NTSTATUS Submit(DEVICE *d, REPORT r) {
    HID_XFER_PACKET p = {(PUCHAR)&r,sizeof(r),1};
    NTSTATUS s = VhfReadReportSubmit(d->vhf,&p);
    if (NT_SUCCESS(s)) d->state = r;
    return s;
}
static NTSTATUS Clear(DEVICE *d) {
    REPORT r = {1,0,0,{0}};
    NTSTATUS s = Submit(d,r);
    d->dirty = !NT_SUCCESS(s);
    return s;
}
#include "state.h"
void Control(WDFQUEUE q,WDFREQUEST req,size_t outLen,size_t inLen,ULONG code) {
    DEVICE *d=Context(WdfIoQueueGetDevice(q));
    WDFFILEOBJECT f=WdfRequestGetFileObject(req);
    NTSTATUS s=STATUS_INVALID_PARAMETER;
    ULONG_PTR bytes=0;
    PUCHAR b;
    WdfWaitLockAcquire(d->lock,NULL);
    if (!d->online || !f || Client(f)->closed) s=STATUS_DEVICE_NOT_READY;
    else if (code==CODE(0) && !inLen && outLen==4) {
        s=WdfRequestRetrieveOutputBuffer(req,4,(PVOID*)&b,NULL);
        if (NT_SUCCESS(s)) {
            b[0]=ABI; b[1]=d->owner!=NULL; b[2]=1; b[3]=0;
            bytes=4;
        }
    } else if (code==CODE(1) && inLen==4 && !outLen) {
        s=WdfRequestRetrieveInputBuffer(req,4,(PVOID*)&b,NULL);
        if (NT_SUCCESS(s)) {
            if (b[0]!=ABI || b[3]) s=STATUS_REVISION_MISMATCH;
            else if (b[1]==3 && !b[2]) {
                if (d->owner) s=STATUS_SHARING_VIOLATION;
                else {
                    if (d->dirty) s=Clear(d);
                    if (NT_SUCCESS(s)) d->owner=f;
                }
            } else if (d->owner!=f) s=STATUS_ACCESS_DENIED;
            else s=Change(d,b[1],b[2]);
        }
    } else if (code!=CODE(0) && code!=CODE(1)) s=STATUS_INVALID_DEVICE_REQUEST;
    WdfWaitLockRelease(d->lock);
    WdfRequestCompleteWithInformation(req,s,bytes);
}
void Cleanup(WDFFILEOBJECT f) {
    DEVICE *d=Context(WdfFileObjectGetDevice(f));
    WdfWaitLockAcquire(d->lock,NULL);
    Client(f)->closed=TRUE;
    if (d->owner==f) {
        if (d->online) (void)Clear(d);
        d->owner=NULL;
    }
    WdfWaitLockRelease(d->lock);
}
NTSTATUS Prepare(WDFDEVICE dev,WDFCMRESLIST raw,WDFCMRESLIST translated) {
    DEVICE *d=Context(dev);
    VHF_CONFIG c;
    NTSTATUS s;
    UNREFERENCED_PARAMETER(raw); UNREFERENCED_PARAMETER(translated);
    VHF_CONFIG_INIT(&c,WdfDeviceWdmGetDeviceObject(dev),sizeof(descriptor),descriptor);
    c.VendorID=0x1209; c.ProductID=0x7c18; c.VersionNumber=1;
    s=VhfCreate(&c,&d->vhf);
    if (!NT_SUCCESS(s)) return s;
    return VhfStart(d->vhf);
}
NTSTATUS Enter(WDFDEVICE dev,WDF_POWER_DEVICE_STATE prev) {
    DEVICE *d=Context(dev);
    NTSTATUS s=STATUS_SUCCESS;
    UNREFERENCED_PARAMETER(prev);
    WdfWaitLockAcquire(d->lock,NULL);
    if (d->dirty) s=Clear(d);
    d->online=NT_SUCCESS(s);
    WdfWaitLockRelease(d->lock);
    return s;
}
NTSTATUS Leave(WDFDEVICE dev,WDF_POWER_DEVICE_STATE next) {
    DEVICE *d=Context(dev);
    UNREFERENCED_PARAMETER(next);
    WdfWaitLockAcquire(d->lock,NULL);
    if (d->online) (void)Clear(d);
    d->online=FALSE;
    WdfWaitLockRelease(d->lock);
    return STATUS_SUCCESS;
}
NTSTATUS Release(WDFDEVICE dev,WDFCMRESLIST resources) {
    DEVICE *d=Context(dev);
    UNREFERENCED_PARAMETER(resources);
    if (d->vhf) { VhfDelete(d->vhf,TRUE); d->vhf=NULL; }
    return STATUS_SUCCESS;
}
#define TRY(expr) do { NTSTATUS result=(expr); if (!NT_SUCCESS(result)) return result; } while(0)
NTSTATUS Add(WDFDRIVER driver,PWDFDEVICE_INIT init) {
    WDFDEVICE dev;
    WDF_OBJECT_ATTRIBUTES a;
    WDF_FILEOBJECT_CONFIG files;
    WDF_PNPPOWER_EVENT_CALLBACKS power;
    WDF_IO_QUEUE_CONFIG queue;
    UNREFERENCED_PARAMETER(driver);
    WdfDeviceInitSetDeviceType(init,FILE_DEVICE_UNKNOWN);
    WdfDeviceInitSetCharacteristics(init,FILE_DEVICE_SECURE_OPEN,TRUE);
    WDF_FILEOBJECT_CONFIG_INIT(&files,WDF_NO_EVENT_CALLBACK,WDF_NO_EVENT_CALLBACK,Cleanup);
    WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE(&a,CLIENT);
    WdfDeviceInitSetFileObjectConfig(init,&files,&a);
    WDF_PNPPOWER_EVENT_CALLBACKS_INIT(&power);
    power.EvtDevicePrepareHardware=Prepare; power.EvtDeviceReleaseHardware=Release;
    power.EvtDeviceD0Entry=Enter; power.EvtDeviceD0Exit=Leave;
    WdfDeviceInitSetPnpPowerEventCallbacks(init,&power);
    WDF_OBJECT_ATTRIBUTES_INIT_CONTEXT_TYPE(&a,DEVICE);
    a.ExecutionLevel=WdfExecutionLevelPassive;
    TRY(WdfDeviceCreate(&init,&a,&dev));
    WDF_OBJECT_ATTRIBUTES_INIT(&a); a.ParentObject=dev;
    TRY(WdfWaitLockCreate(&a,&Context(dev)->lock));
    Context(dev)->state.id=1;
    WDF_IO_QUEUE_CONFIG_INIT_DEFAULT_QUEUE(&queue,WdfIoQueueDispatchSequential);
    queue.EvtIoDeviceControl=Control;
    queue.PowerManaged=WdfFalse;
    TRY(WdfIoQueueCreate(dev,&queue,WDF_NO_OBJECT_ATTRIBUTES,NULL));
    return WdfDeviceCreateDeviceInterface(dev,&InterfaceId,NULL);
}
NTSTATUS DriverEntry(PDRIVER_OBJECT obj,PUNICODE_STRING path) {
    WDF_DRIVER_CONFIG config;
    WDF_DRIVER_CONFIG_INIT(&config,Add);
    return WdfDriverCreate(obj,path,WDF_NO_OBJECT_ATTRIBUTES,&config,WDF_NO_HANDLE);
}


