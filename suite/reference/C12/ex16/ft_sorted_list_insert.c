#include "ft_list.h"
void ft_sorted_list_insert(t_list **begin_list, void *data, int (*cmp)())
{
    t_list *node;
    t_list *cur;
    node = ft_create_elem(data);
    if (!node)
        return ;
    if (!*begin_list || cmp(data, (*begin_list)->data) < 0)
    {
        node->next = *begin_list;
        *begin_list = node;
        return ;
    }
    cur = *begin_list;
    while (cur->next && cmp(data, cur->next->data) >= 0)
        cur = cur->next;
    node->next = cur->next;
    cur->next = node;
}
