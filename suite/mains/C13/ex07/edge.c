#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n = malloc(sizeof(*n)); n->item = it; n->left = l; n->right = r; return n; }
__attribute__((unused)) static void free_tree(t_btree *n){ if (!n) return; free_tree(n->left); free_tree(n->right); free(n); }

void btree_apply_by_level(t_btree *root, void (*applyf)(void *item, int current_level, int is_first_elem));
static void show(void *item, int level, int first){ printf("%d %d %s\n", level, first, (char *)item); }
int main(void){
    t_btree *a = mk("a", 0, 0);
    btree_apply_by_level(a, show);
    t_btree *x = mk("x", 0, 0);
    t_btree *r = mk("r", 0, x);
    btree_apply_by_level(r, show);
    free(a); free(x); free(r);
    return 0;
}
