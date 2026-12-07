//! Helpers the subject says the moulinette supplies, linked only when the
//! student calls them and does not define them.

pub const CREATE_ELEM: &str = r#"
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
"#;

pub const BTREE_CREATE: &str = r#"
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
"#;

pub const STOCK_HEADER: &str = r#"
#ifndef FT_STOCK_STR_H
# define FT_STOCK_STR_H
typedef struct s_stock_str
{
    int size;
    char *str;
    char *copy;
} t_stock_str;
#endif
"#;
