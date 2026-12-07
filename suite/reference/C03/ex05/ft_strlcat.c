unsigned int ft_strlcat(char *dest, char *src, unsigned int size)
{
    unsigned int d;
    unsigned int s;
    unsigned int i;
    d = 0;
    while (d < size && dest[d])
        d++;
    s = 0;
    while (src[s])
        s++;
    if (d == size)
        return (size + s);
    i = 0;
    while (src[i] && d + i + 1 < size)
    {
        dest[d + i] = src[i];
        i++;
    }
    dest[d + i] = 0;
    return (d + s);
}
