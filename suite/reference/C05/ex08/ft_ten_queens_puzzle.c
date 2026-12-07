#include <unistd.h>
static int g_col[10];
static int g_count;
static void print_one(void)
{
    char s[11];
    int i;
    i = 0;
    while (i < 10)
    {
        s[i] = (char)('0' + g_col[i]);
        i++;
    }
    s[10] = '\n';
    write(1, s, 11);
}
static int ok(int row, int c)
{
    int r;
    int d;
    r = 0;
    while (r < row)
    {
        d = g_col[r] - c;
        if (d < 0)
            d = -d;
        if (g_col[r] == c || d == row - r)
            return (0);
        r++;
    }
    return (1);
}
static void rec(int row)
{
    int c;
    if (row == 10)
    {
        print_one();
        g_count++;
        return ;
    }
    c = 0;
    while (c < 10)
    {
        if (ok(row, c))
        {
            g_col[row] = c;
            rec(row + 1);
        }
        c++;
    }
}
int ft_ten_queens_puzzle(void)
{
    g_count = 0;
    rec(0);
    return (g_count);
}
