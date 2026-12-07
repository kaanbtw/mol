#include "ft_list.h"
t_list *ft_list_push_strs(int size, char **strs)
{
    t_list *head;
    int i;
    head = 0;
    i = 0;
    while (i < size)
    {
        t_list *node;
        node = ft_create_elem(strs[i]);
        if (!node)
            return (0);
        node->next = head;
        head = node;
        i++;
    }
    return (head);
}
