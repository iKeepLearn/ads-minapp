const util = require('../utils/util')
Page({

  data: {

  },


  async onShow() {
    const isAdmin = await util.isAdmin()
    this.setData({
      isAdmin
    })
  },


  async goUrl(e) {
    const isAdmin = await util.isAdmin()
    if (isAdmin) {
      const url = e.currentTarget.dataset.url
      wx.navigateTo({
        url,
      })
    }

  },
})