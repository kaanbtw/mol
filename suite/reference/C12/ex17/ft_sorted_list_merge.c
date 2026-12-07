#include "ft_list.h"
static void sort(t_list **begin, int (*cmp)())
{
    int swapped;
    swapped = 1;
    if (!*begin)
        return ;
    while (swapped)
    {
        t_list *a;
        swapped = 0;
        a = *begin;
        while (a->next)
        {
            if (cmp(a->data, a->next->data) > 0)
            {
                void *tmp;
                tmp = a->data;
                a->data = a->next->data;
                a->next->data = tmp;
                swapped = 1;
            }
            a = a->next;
        }
    }
}
void ft_sorted_list_merge(t_list **begin_list1, t_list *begin_list2, int (*cmp)())
{
    t_list *cur;
    if (!*begin_list1)
        *begin_list1 = begin_list2;
    else
    {
        cur = *begin_list1;
        while (cur->next)
            cur = cur->next;
        cur->next = begin_list2;
    }
    sort(begin_list1, cmp);
}
