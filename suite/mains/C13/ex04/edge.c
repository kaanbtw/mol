#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n = malloc(sizeof(*n)); n->item = it; n->left = l; n->right = r; return n; }
__attribute__((unused)) static void free_tree(t_btree *n){ if (!n) return; free_tree(n->left); free_tree(n->right); free(n); }

void btree_insert_data(t_btree **root, void *item, int (*cmpf)(void *, void *));
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_btree *r = 0;
    btree_insert_data(&r, "m", cmp);
    btree_insert_data(&r, "m", cmp);
    btree_insert_data(&r, "a", cmp);
    printf("%s %s %s %d\n", (char *)r->item, (char *)r->left->item, (char *)r->right->item, r->left->left == 0 && r->right->right == 0);
    free_tree(r);
    return 0;
}
