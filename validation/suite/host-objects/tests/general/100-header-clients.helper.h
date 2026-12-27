#pragma once

struct Packet { char tag; int value; };
#ifdef WIDE
static int local() { return 20; }
#else
static int local() { return 10; }
#endif

static int result()
{
    return local() + OFFSET + sizeof(Packet) + __LINE__;
}
