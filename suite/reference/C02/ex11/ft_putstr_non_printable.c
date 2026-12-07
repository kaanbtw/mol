#include <unistd.h>
void ft_putstr_non_printable(char *str)
{
    char *hex;
    hex = "0123456789abcdef";
    while (*str)
    {
        unsigned char c;
        c = (unsigned char)*str;
        if (c >= 32 && c <= 126)
            write(1, str, 1);
        else
        {
            char o[3];
            o[0] = '\\';
            o[1] = hex[c >> 4];
            o[2] = hex[c & 15];
            write(1, o, 3);
        }
        str++;
    }
}
