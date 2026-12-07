#include "ft_list.h"
void ft_list_push_back(t_list **begin_list, void *data)
{
    t_list *node;
    t_list *cur;
    node = ft_create_elem(data);
    if (!node)
        return ;
    if (!*begin_list)
    {
        *begin_list = node;
        return ;
    }
    cur = *begin_list;
    while (cur->next)
        cur = cur->next;
    cur->next = node;
}
