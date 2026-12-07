#include <unistd.h>
static long parse(char *s)
{
    int i;
    int sign;
    long n;
    i = 0;
    sign = 1;
    n = 0;
    while (s[i] == ' ' || (s[i] >= 9 && s[i] <= 13))
        i++;
    while (s[i] == '+' || s[i] == '-')
    {
        if (s[i] == '-')
            sign = -sign;
        i++;
    }
    while (s[i] >= '0' && s[i] <= '9')
    {
        n = n * 10 + (s[i] - '0');
        i++;
    }
    return (sign * n);
}
static void putnbr(long n)
{
    char buf[32];
    int i;
    unsigned long v;
    i = 0;
    if (n < 0)
    {
        write(1, "-", 1);
        v = (unsigned long)(-(n + 1)) + 1;
    }
    else
        v = (unsigned long)n;
    if (v == 0)
    {
        write(1, "0", 1);
        return ;
    }
    while (v)
    {
        buf[i++] = (char)('0' + (v % 10));
        v /= 10;
    }
    while (i > 0)
        write(1, &buf[--i], 1);
}
int main(int argc, char **argv)
{
    long a;
    long b;
    char op;
    if (argc != 4)
        return (0);
    if (!argv[2][0] || argv[2][1] || !(argv[2][0] == '+' || argv[2][0] == '-'
            || argv[2][0] == '*' || argv[2][0] == '/' || argv[2][0] == '%'))
    {
        write(1, "0\n", 2);
        return (0);
    }
    op = argv[2][0];
    a = parse(argv[1]);
    b = parse(argv[3]);
    if (op == '/' && b == 0)
    {
        write(1, "Stop : division by zero\n", 24);
        return (0);
    }
    if (op == '%' && b == 0)
    {
        write(1, "Stop : modulo by zero\n", 22);
        return (0);
    }
    if (op == '+')
        putnbr(a + b);
    else if (op == '-')
        putnbr(a - b);
    else if (op == '*')
        putnbr(a * b);
    else if (op == '/')
        putnbr(a / b);
    else
        putnbr(a % b);
    write(1, "\n", 1);
    return (0);
}
