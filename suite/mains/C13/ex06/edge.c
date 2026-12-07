#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n = malloc(sizeof(*n)); n->item = it; n->left = l; n->right = r; return n; }
__attribute__((unused)) static void free_tree(t_btree *n){ if (!n) return; free_tree(n->left); free_tree(n->right); free(n); }

int btree_level_count(t_btree *root);
int main(void){
    t_btree *a = mk("a", 0, 0);
    t_btree *b = mk("b", a, 0);
    t_btree *c = mk("c", b, 0);
    t_btree *x = mk("x", 0, 0);
    t_btree *r = mk("r", 0, x);
    printf("%d\n%d\n", btree_level_count(c), btree_level_count(r));
    free(a); free(b); free(c); free(x); free(r);
    return 0;
}
