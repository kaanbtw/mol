#include "ft_list.h"
void ft_list_sort(t_list **begin_list, int (*cmp)())
{
    t_list *a;
    int swapped;
    if (!*begin_list)
        return ;
    swapped = 1;
    while (swapped)
    {
        swapped = 0;
        a = *begin_list;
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
