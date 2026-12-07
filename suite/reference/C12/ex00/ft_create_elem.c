#include "ft_list.h"
#include <stdlib.h>
t_list *ft_create_elem(void *data)
{
    t_list *node;
    node = malloc(sizeof(*node));
    if (!node)
        return (0);
    node->data = data;
    node->next = 0;
    return (node);
}
