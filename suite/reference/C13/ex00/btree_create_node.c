#include "ft_btree.h"
#include <stdlib.h>
t_btree *btree_create_node(void *item)
{
    t_btree *node;
    node = malloc(sizeof(*node));
    if (!node)
        return (0);
    node->item = item;
    node->left = 0;
    node->right = 0;
    return (node);
}
