#include "ft_list.h"
#include <stdlib.h>
void ft_list_remove_if(t_list **begin_list, void *data_ref, int (*cmp)(), void (*free_fct)(void *))
{
    t_list *cur;
    t_list *prev;
    prev = 0;
    cur = *begin_list;
    while (cur)
    {
        if (cmp(cur->data, data_ref) == 0)
        {
            t_list *drop;
            drop = cur;
            cur = cur->next;
            if (prev)
                prev->next = cur;
            else
                *begin_list = cur;
            free_fct(drop->data);
            free(drop);
        }
        else
        {
            prev = cur;
            cur = cur->next;
        }
    }
}
