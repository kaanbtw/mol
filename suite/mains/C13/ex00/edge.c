#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n = malloc(sizeof(*n)); n->item = it; n->left = l; n->right = r; return n; }
__attribute__((unused)) static void free_tree(t_btree *n){ if (!n) return; free_tree(n->left); free_tree(n->right); free(n); }

t_btree *btree_create_node(void *item);
int main(void){
    t_btree *n = btree_create_node(0);
    printf("%d %d %d\n", n->item == 0, n->left == 0, n->right == 0);
    free(n);
    return 0;
}
