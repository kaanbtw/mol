#include <unistd.h>
static void put_hex(unsigned long long v, int width)
{
    char buf[16];
    char *h;
    int i;
    h = "0123456789abcdef";
    i = width;
    while (i > 0)
    {
        i--;
        buf[i] = h[v & 15];
        v >>= 4;
    }
    write(1, buf, width);
}
static void line(unsigned char *p, unsigned int off, unsigned int size)
{
    unsigned int i;
    unsigned char c;
    put_hex((unsigned long long)(unsigned long)(p + off), 16);
    write(1, ": ", 2);
    i = 0;
    while (i < 16)
    {
        if (off + i < size)
            put_hex(p[off + i], 2);
        else
            write(1, "  ", 2);
        if (i % 2 == 1)
            write(1, " ", 1);
        i++;
    }
    i = 0;
    while (i < 16 && off + i < size)
    {
        c = p[off + i];
        if (c >= 32 && c <= 126)
            write(1, &c, 1);
        else
            write(1, ".", 1);
        i++;
    }
    write(1, "\n", 1);
}
void *ft_print_memory(void *addr, unsigned int size)
{
    unsigned int off;
    off = 0;
    while (off < size)
    {
        line((unsigned char *)addr, off, size);
        off += 16;
    }
    return (addr);
}
