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

/// C09 ex01: only the Makefile is turned in. The moulinette tests it with its
/// own files: sources in `srcs/`, the header in `includes/`.
pub const LIBFT_TREE: &[(&str, &str)] = &[
    (
        "srcs/ft_putchar.c",
        "#include <unistd.h>\nvoid ft_putchar(char c)\n{\n    write(1, &c, 1);\n}\n",
    ),
    (
        "srcs/ft_swap.c",
        "void ft_swap(int *a, int *b)\n{\n    int t;\n    t = *a;\n    *a = *b;\n    *b = t;\n}\n",
    ),
    (
        "srcs/ft_putstr.c",
        "#include <unistd.h>\nvoid ft_putstr(char *str)\n{\n    int i;\n    i = 0;\n    while (str[i])\n        i++;\n    write(1, str, i);\n}\n",
    ),
    (
        "srcs/ft_strlen.c",
        "int ft_strlen(char *str)\n{\n    int i;\n    i = 0;\n    while (str[i])\n        i++;\n    return (i);\n}\n",
    ),
    (
        "srcs/ft_strcmp.c",
        "int ft_strcmp(char *s1, char *s2)\n{\n    int i;\n    i = 0;\n    while (s1[i] && s1[i] == s2[i])\n        i++;\n    return ((unsigned char)s1[i] - (unsigned char)s2[i]);\n}\n",
    ),
    (
        "includes/ft.h",
        "#ifndef FT_H\n# define FT_H\nvoid ft_putchar(char c);\nvoid ft_swap(int *a, int *b);\nvoid ft_putstr(char *str);\nint ft_strlen(char *str);\nint ft_strcmp(char *s1, char *s2);\n#endif\n",
    ),
];

/// C12 ex08 (ft_list_reverse) is compiled with the moulinette's own
/// ft_list.h, so the student turns in only the .c file.
pub const LIST_HEADER: &str = r#"
#ifndef FT_LIST_H
# define FT_LIST_H
typedef struct s_list
{
    struct s_list *next;
    void *data;
} t_list;
t_list *ft_create_elem(void *data);
#endif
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
