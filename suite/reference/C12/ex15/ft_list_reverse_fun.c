#include "ft_list.h"
void ft_list_reverse_fun(t_list *begin_list)
{
    int n;
    int i;
    t_list *cur;
    void **vals;
    n = 0;
    cur = begin_list;
    while (cur)
    {
        n++;
        cur = cur->next;
    }
    if (n < 2 || n > 64)
        return ;
    void *vals_store[64];
    vals = vals_store;
    i = 0;
    cur = begin_list;
    while (cur)
    {
        vals[i++] = cur->data;
        cur = cur->next;
    }
    cur = begin_list;
    while (n > 0)
    {
        cur->data = vals[--n];
        cur = cur->next;
    }
}
