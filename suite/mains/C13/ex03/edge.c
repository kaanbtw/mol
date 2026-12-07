#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n = malloc(sizeof(*n)); n->item = it; n->left = l; n->right = r; return n; }
__attribute__((unused)) static void free_tree(t_btree *n){ if (!n) return; free_tree(n->left); free_tree(n->right); free(n); }

void btree_apply_suffix(t_btree *root, void (*applyf)(void *));
static void show(void *p){ printf("%s", (char *)p); }
int main(void){
    t_btree *a = mk("a", 0, 0);
    btree_apply_suffix(a, show);
    printf("\n");
    t_btree *c = mk("c", a, 0);
    btree_apply_suffix(c, show);
    printf("\n");
    free(c); free(a);
    return 0;
}
