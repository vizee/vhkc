static NTSTATUS Change(DEVICE *d, UCHAR op, UCHAR k) {
    REPORT r = d->state;
    ULONG i, freeIndex = 6;
    if (op == 0 && !k) return Clear(d);
    if (op != 1 && op != 2) return STATUS_INVALID_PARAMETER;
    if (k >= 0xe0 && k <= 0xe7) {
        UCHAR mask = (UCHAR)(1u << (k-0xe0));
        if (op == 1) r.mods |= mask;
        else r.mods &= (UCHAR)~mask;
    } else {
        if (k < 4 || k > 0x73) return STATUS_INVALID_PARAMETER;
        for (i=0;i<6;i++) {
            if (!r.keys[i]) freeIndex=i;
            if (r.keys[i]==k) {
                if (op==1) return STATUS_SUCCESS;
                r.keys[i]=0;
                return Submit(d,r);
            }
        }
        if (op==2) return STATUS_SUCCESS;
        if (freeIndex==6) return STATUS_BUFFER_OVERFLOW;
        r.keys[freeIndex]=k;
        return Submit(d,r);
    }
    return r.mods==d->state.mods ? STATUS_SUCCESS : Submit(d,r);
}

