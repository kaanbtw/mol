#include "ft_btree.h"
#include <stdio.h>
#include <stdlib.h>
void btree_apply_by_level(t_btree *root, void (*applyf)(void *item, int current_level, int is_first_elem));
static t_btree *mk(void *it, t_btree *l, t_btree *r){ t_btree *n=malloc(sizeof(*n)); n->item=it; n->left=l; n->right=r; return n; }
static void show(void *item, int level, int first){ printf("%d %d %s\n", level, first, (char *)item); }
int main(void){
    t_btree *a = mk("a", 0, 0);
    t_btree *c = mk("c", 0, 0);
    t_btree *b = mk("b", a, c);
    btree_apply_by_level(0, show);
    btree_apply_by_level(b, show);
    free(a); free(c); free(b);
    return 0;
}
